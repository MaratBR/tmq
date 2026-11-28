//! SQLite persistence for the site context.

use super::error::SiteError;
use super::settings::{Backup, Counts, Settings, SiteName, Theme};
use crate::backend::color::Color;
use sqlx::SqlitePool;

#[derive(Clone)]
pub(super) struct SiteStore {
    pool: SqlitePool,
}

impl SiteStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Create the settings row if missing; other columns take their SQL defaults.
    pub async fn ensure_settings(&self, hide_from_search: bool) -> Result<(), SiteError> {
        sqlx::query("INSERT OR IGNORE INTO site_settings (id, hide_from_search) VALUES (1, ?)")
            .bind(hide_from_search)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn settings(&self) -> Result<Settings, SiteError> {
        let (site_name, allow_sign_up, hide_from_search, primary_color, survey_colors, theme): (
            String,
            bool,
            bool,
            i64,
            bool,
            i64,
        ) = sqlx::query_as(
            "SELECT site_name, allow_sign_up, hide_from_search, primary_color, survey_colors, theme
             FROM site_settings WHERE id = 1",
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(Settings {
            site_name: SiteName::from_trusted(site_name),
            allow_sign_up,
            hide_from_search,
            primary_color: Color::from_db(primary_color).unwrap_or(Color::DEFAULT_PRIMARY),
            survey_colors,
            theme: Theme::from_db(theme).unwrap_or_default(),
        })
    }

    pub async fn save_settings(&self, s: &Settings) -> Result<(), SiteError> {
        sqlx::query(
            "UPDATE site_settings SET site_name = ?, allow_sign_up = ?, hide_from_search = ?,
                    primary_color = ?, survey_colors = ?, theme = ?
             WHERE id = 1",
        )
        .bind(s.site_name.as_str())
        .bind(s.allow_sign_up)
        .bind(s.hide_from_search)
        .bind(s.primary_color.to_db())
        .bind(s.survey_colors)
        .bind(s.theme.to_db())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Reads other contexts' tables, count only.
    pub async fn counts(&self) -> Result<Counts, SiteError> {
        let (users, surveys, responses): (i64, i64, i64) = sqlx::query_as(
            "SELECT (SELECT COUNT(*) FROM users), (SELECT COUNT(*) FROM surveys),
                    (SELECT COUNT(*) FROM responses)",
        )
        .fetch_one(&self.pool)
        .await?;
        let n = |v: i64| u64::try_from(v).unwrap_or_default();
        Ok(Counts {
            users: n(users),
            surveys: n(surveys),
            responses: n(responses),
        })
    }

    /// A consistent copy of the database, written by `VACUUM INTO` to a temp file
    /// that is read back and removed. Readers and writers carry on meanwhile.
    pub async fn backup(&self) -> Result<Backup, SiteError> {
        let internal = |e: &dyn std::fmt::Display| SiteError::Internal(e.to_string());
        let id = crate::backend::crypto::random_bytes::<16>().map_err(|e| internal(&e))?;
        let id: String = id.iter().map(|b| format!("{b:02x}")).collect();
        let path = std::env::temp_dir().join(format!("tmq-backup-{id}.db"));
        let target = path
            .to_str()
            .ok_or_else(|| internal(&"temp dir path is not UTF-8"))?;
        let date: String = sqlx::query_scalar("SELECT date('now')")
            .fetch_one(&self.pool)
            .await?;
        let made = sqlx::query("VACUUM INTO ?")
            .bind(target)
            .execute(&self.pool)
            .await;
        let file = match made {
            Ok(_) => tokio::fs::read(&path).await.map_err(|e| internal(&e)),
            Err(e) => Err(e.into()),
        };
        // also after a failed VACUUM INTO, which may leave a partial file
        let _ = tokio::fs::remove_file(&path).await;
        Ok(Backup { file: file?, date })
    }
}
