//! Site use cases. Entry point for the api layer.

use super::error::SiteError;
use super::settings::{Backup, Counts, NewSettings, Settings};
use super::store::SiteStore;
use crate::backend::accounts::User;
use sqlx::SqlitePool;
use std::sync::{Arc, PoisonError, RwLock};
use tokio::sync::Mutex;

/// Settings are kept in memory, so reading them costs no query.
/// This process is the only writer.
#[derive(Clone)]
pub struct SiteService {
    store: SiteStore,
    current: Arc<RwLock<Settings>>,
    /// One update at a time, so memory matches the db.
    writing: Arc<Mutex<()>>,
}

impl SiteService {
    /// Read the settings, creating them on first start. `hide_from_search`
    /// is the default for a new site (`tmq.toml`); later the db wins.
    pub async fn load(pool: SqlitePool, hide_from_search: bool) -> Result<Self, SiteError> {
        let store = SiteStore::new(pool);
        store.ensure_settings(hide_from_search).await?;
        let current = store.settings().await?;
        Ok(Self {
            store,
            current: Arc::new(RwLock::new(current)),
            writing: Arc::default(),
        })
    }

    /// Current settings. Cheap: no query.
    pub fn get(&self) -> Settings {
        self.current
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Admins only, else `NotFound`.
    pub async fn update(&self, actor: &User, new: NewSettings) -> Result<Settings, SiteError> {
        require_admin(actor)?;
        let settings = new.validate()?;
        let _writing = self.writing.lock().await;
        self.store.save_settings(&settings).await?;
        *self.current.write().unwrap_or_else(PoisonError::into_inner) = settings.clone();
        Ok(settings)
    }

    /// Users, surveys and responses on the site. Admins only, else `NotFound`.
    pub async fn counts(&self, actor: &User) -> Result<Counts, SiteError> {
        require_admin(actor)?;
        self.store.counts().await
    }

    /// A copy of the whole database: users with password hashes, the session signing
    /// key, surveys and responses. Uploaded files are not in it. Admins only, else `NotFound`.
    pub async fn backup(&self, actor: &User) -> Result<Backup, SiteError> {
        require_admin(actor)?;
        self.store.backup().await
    }
}

fn require_admin(actor: &User) -> Result<(), SiteError> {
    if actor.is_admin() {
        Ok(())
    } else {
        Err(SiteError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::accounts::AccountService;
    use crate::backend::color::Color;

    const PW: &str = "correct horse";

    /// Site service plus a signed-in admin and a plain user.
    async fn setup(hide: bool) -> (SiteService, User, User, SqlitePool) {
        let pool = crate::backend::db::test_pool().await;
        let accounts = AccountService::new(pool.clone());
        accounts.create_default_admin().await.unwrap();
        let (admin, _) = accounts.sign_in("admin", "admin".into()).await.unwrap();
        let (user, _) = accounts.register("alice", PW.into()).await.unwrap();
        let site = SiteService::load(pool.clone(), hide).await.unwrap();
        (site, admin, user, pool)
    }

    fn new(name: &str, sign_up: bool, hide: bool) -> NewSettings {
        NewSettings {
            site_name: name.into(),
            allow_sign_up: sign_up,
            hide_from_search: hide,
            primary_color: "#2f5bea".into(),
            survey_colors: true,
            theme: "blocky".into(),
        }
    }

    #[tokio::test]
    async fn defaults_on_first_start() {
        let (site, ..) = setup(true).await;
        let s = site.get();
        assert_eq!(s.site_name.as_str(), "tmq");
        assert!(s.allow_sign_up);
        assert!(s.hide_from_search);
        assert_eq!(s.primary_color, Color::DEFAULT_PRIMARY);
        assert!(s.survey_colors);
        assert_eq!(s.theme, crate::backend::site::Theme::Pane);

        let (site, ..) = setup(false).await;
        assert!(!site.get().hide_from_search);
    }

    #[tokio::test]
    async fn admin_updates_and_restart_keeps_them() {
        let (site, admin, _, pool) = setup(false).await;
        let changed = NewSettings {
            primary_color: "#E0A100".into(),
            survey_colors: false,
            theme: "station".into(),
            ..new("  Team polls ", false, true)
        };
        site.update(&admin, changed).await.unwrap();
        let s = site.get();
        assert_eq!(s.site_name.as_str(), "Team polls");
        assert_eq!(s.primary_color.to_string(), "#e0a100");
        assert!(!s.survey_colors);
        assert_eq!(s.theme, crate::backend::site::Theme::Station);
        assert!(!s.allow_sign_up);
        assert!(s.hide_from_search);

        // the config default only applies to a new site
        let again = SiteService::load(pool, false).await.unwrap();
        assert_eq!(again.get(), s);
    }

    #[tokio::test]
    async fn only_admins_update() {
        let (site, admin, user, _) = setup(false).await;
        assert!(matches!(
            site.update(&user, new("Mine", true, false)).await,
            Err(SiteError::NotFound)
        ));
        assert!(matches!(
            site.update(&admin, new(" ", true, false)).await,
            Err(SiteError::InvalidName { max: 60 })
        ));
        let bad_color = NewSettings {
            primary_color: "blue".into(),
            ..new("Mine", true, false)
        };
        assert!(matches!(
            site.update(&admin, bad_color).await,
            Err(SiteError::InvalidColor)
        ));
        let bad_theme = NewSettings {
            theme: "neon".into(),
            ..new("Mine", true, false)
        };
        assert!(matches!(
            site.update(&admin, bad_theme).await,
            Err(SiteError::InvalidTheme)
        ));
        assert_eq!(site.get().site_name.as_str(), "tmq");
        assert!(matches!(site.counts(&user).await, Err(SiteError::NotFound)));
    }

    #[tokio::test]
    async fn backup_is_a_database_admins_get() {
        // a file db like a real site's: VACUUM INTO from the in-memory test db stays in memory
        let dir = std::env::temp_dir().join(format!("tmq-backup-test-{}", std::process::id()));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let url = format!("sqlite://{}", dir.join("site.db").display());
        let pool = crate::backend::db::connect(&url).await.unwrap();
        let accounts = AccountService::new(pool.clone());
        accounts.create_default_admin().await.unwrap();
        let (admin, _) = accounts.sign_in("admin", "admin".into()).await.unwrap();
        let (user, _) = accounts.register("alice", PW.into()).await.unwrap();
        let site = SiteService::load(pool.clone(), false).await.unwrap();

        assert!(matches!(site.backup(&user).await, Err(SiteError::NotFound)));
        let backup = site.backup(&admin).await.unwrap();
        assert!(backup.file.starts_with(b"SQLite format 3\0"));
        assert_eq!(backup.date.len(), "2026-11-28".len());

        // it opens as a database with the same rows
        let copy_path = dir.join("copy.db");
        tokio::fs::write(&copy_path, &backup.file).await.unwrap();
        let copy = SqlitePool::connect(&format!("sqlite://{}", copy_path.display()))
            .await
            .unwrap();
        let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&copy)
            .await
            .unwrap();
        copy.close().await;
        pool.close().await;
        tokio::fs::remove_dir_all(&dir).await.unwrap();
        assert_eq!(users, 2);
    }

    #[tokio::test]
    async fn counts() {
        let (site, admin, ..) = setup(false).await;
        let c = site.counts(&admin).await.unwrap();
        assert_eq!(
            c,
            Counts {
                users: 2,
                surveys: 0,
                responses: 0
            }
        );
    }
}
