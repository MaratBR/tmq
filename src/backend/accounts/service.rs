//! Account use cases. Entry point for the api layer.

use super::error::AccountError;
use super::session::{SessionToken, SigningKey};
use super::store::AccountStore;
use super::user::{Password, Role, User, UserId, UserPage, Username};
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::OnceCell;

/// First account on an empty database. Its password skips the policy so
/// the first sign-in is easy; it must be changed after.
pub const DEFAULT_ADMIN: &str = "admin";
const DEFAULT_ADMIN_PASSWORD: &str = "admin";

#[derive(Clone)]
pub struct AccountService {
    store: AccountStore,
    /// Read from the db on first use.
    key: Arc<OnceCell<SigningKey>>,
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock before 1970")
        .as_secs() as i64
}

impl AccountService {
    pub fn new(pool: SqlitePool) -> Self {
        Self {
            store: AccountStore::new(pool),
            key: Arc::default(),
        }
    }

    /// Create the default admin (role admin) if there are no users yet.
    /// `None` when users exist.
    pub async fn create_default_admin(&self) -> Result<Option<UserId>, AccountError> {
        if self.store.has_users().await? {
            return Ok(None);
        }
        let username = Username::parse(DEFAULT_ADMIN)?;
        let hash = Password::unchecked(DEFAULT_ADMIN_PASSWORD).hash().await?;
        self.store.insert_first_user(&username, &hash).await
    }

    /// Whether the default admin exists with its default password.
    pub async fn default_admin_password_unchanged(&self) -> Result<bool, AccountError> {
        match self.store.user_by_username(DEFAULT_ADMIN).await? {
            Some(user) => Ok(user
                .password_hash
                .matches(DEFAULT_ADMIN_PASSWORD.into())
                .await?),
            None => Ok(false),
        }
    }

    /// Create user and sign them in.
    pub async fn register(
        &self,
        username: &str,
        password: String,
    ) -> Result<(User, SessionToken), AccountError> {
        let user = self.insert(username, password, Role::User).await?;
        let token = self.issue(&user).await?;
        Ok((user, token))
    }

    /// An admin adds an account, e.g. while sign-ups are closed. Admins only, else `NotFound`.
    pub async fn create_user(
        &self,
        actor: &User,
        username: &str,
        password: String,
        role: Role,
    ) -> Result<User, AccountError> {
        require_admin(actor)?;
        self.insert(username, password, role).await
    }

    async fn insert(
        &self,
        username: &str,
        password: String,
        role: Role,
    ) -> Result<User, AccountError> {
        let username = Username::parse(username)?;
        let hash = Password::parse(password)?.hash().await?;
        let id = self.store.insert_user(&username, &hash, role).await?;
        Ok(User {
            id,
            username,
            role,
            password_hash: hash,
            session_epoch: 0,
        })
    }

    pub async fn sign_in(
        &self,
        username: &str,
        password: String,
    ) -> Result<(User, SessionToken), AccountError> {
        let user = self
            .store
            .user_by_username(username.trim())
            .await?
            .ok_or(AccountError::WrongCredentials)?;
        if !user.password_hash.matches(password).await? {
            return Err(AccountError::WrongCredentials);
        }
        // only after the password, so guessers learn nothing
        if user.role == Role::Banned {
            return Err(AccountError::Banned);
        }
        let token = self.issue(&user).await?;
        Ok((user, token))
    }

    /// User of a valid session token: signed by this site, not expired, for a user who
    /// still exists, is not banned and has not ended their sessions since.
    pub async fn authenticate(&self, token: &SessionToken) -> Result<Option<User>, AccountError> {
        let Some(claims) = self.key().await?.verify(token, now()) else {
            return Ok(None);
        };
        let user = self.store.user_by_id(UserId(claims.sub)).await?;
        Ok(user.filter(|u| u.session_epoch == claims.ver && u.role != Role::Banned))
    }

    /// CSRF token for forms sent with this session. Changes with the session token.
    pub async fn csrf_token(&self, token: &SessionToken) -> Result<String, AccountError> {
        Ok(self.key().await?.csrf(token))
    }

    /// Whether `csrf` belongs to this session token.
    pub async fn check_csrf(&self, token: &SessionToken, csrf: &str) -> Result<bool, AccountError> {
        Ok(self.key().await?.check_csrf(token, csrf))
    }

    pub async fn change_username(
        &self,
        user: &User,
        new_username: &str,
    ) -> Result<Username, AccountError> {
        let username = Username::parse(new_username)?;
        self.store.rename_user(user.id, &username).await?;
        Ok(username)
    }

    /// Ends every session of the user. Returns a new token for the browser that
    /// asked, so it stays signed in.
    pub async fn change_password(
        &self,
        user: &User,
        current_password: String,
        new_password: String,
    ) -> Result<SessionToken, AccountError> {
        let new_password = Password::parse(new_password)?;
        self.confirm_password(user, current_password).await?;
        let hash = new_password.hash().await?;
        let session_epoch = self.store.set_password(user.id, &hash).await?;
        self.issue(&User {
            session_epoch,
            ..user.clone()
        })
        .await
    }

    /// The last admin cannot leave: `LastAdmin`.
    pub async fn delete_account(&self, user: &User, password: String) -> Result<(), AccountError> {
        self.confirm_password(user, password).await?;
        self.store.delete_user(user.id).await
    }

    /// Page `page` (0-based) of the users, newest first, `UserPage::SIZE` a page.
    /// A page past the end gives the last one. Admins only, else `NotFound`.
    pub async fn users(&self, actor: &User, page: u32) -> Result<UserPage, AccountError> {
        require_admin(actor)?;
        let total = self.store.count_users().await?;
        let pages = total.div_ceil(u64::from(UserPage::SIZE)).max(1);
        let pages = u32::try_from(pages).unwrap_or(u32::MAX);
        let page = page.min(pages - 1);
        let offset = u64::from(page) * u64::from(UserPage::SIZE);
        let users = self.store.users(UserPage::SIZE, offset).await?;
        Ok(UserPage { users, page, pages })
    }

    /// Make a user admin, take it back, ban or unban them. Admins only, else `NotFound`.
    /// An admin cannot demote or ban themself, and the site keeps at least one admin.
    /// A ban ends the user's sessions.
    pub async fn set_role(
        &self,
        actor: &User,
        target: UserId,
        role: Role,
    ) -> Result<(), AccountError> {
        require_admin(actor)?;
        if target == actor.id && role != Role::Admin {
            return Err(AccountError::DemoteSelf);
        }
        self.store.set_role(target, role).await
    }

    async fn confirm_password(&self, user: &User, password: String) -> Result<(), AccountError> {
        if user.password_hash.matches(password).await? {
            Ok(())
        } else {
            Err(AccountError::WrongPassword)
        }
    }

    async fn key(&self) -> Result<&SigningKey, AccountError> {
        self.key.get_or_try_init(|| self.store.signing_key()).await
    }

    async fn issue(&self, user: &User) -> Result<SessionToken, AccountError> {
        Ok(self.key().await?.issue(user.id, user.session_epoch, now()))
    }
}

fn require_admin(actor: &User) -> Result<(), AccountError> {
    if actor.is_admin() {
        Ok(())
    } else {
        Err(AccountError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn service() -> AccountService {
        AccountService::new(crate::backend::db::test_pool().await)
    }

    const PW: &str = "correct horse";

    #[tokio::test]
    async fn default_admin_only_on_empty_db() {
        let svc = service().await;
        assert!(!svc.default_admin_password_unchanged().await.unwrap());
        let id = svc.create_default_admin().await.unwrap().unwrap();
        assert_eq!(svc.create_default_admin().await.unwrap(), None);

        let (admin, _) = svc.sign_in("admin", "admin".into()).await.unwrap();
        assert_eq!(admin.id, id);
        assert_eq!(admin.role, Role::Admin);
        assert!(svc.default_admin_password_unchanged().await.unwrap());
        svc.change_password(&admin, "admin".into(), PW.into())
            .await
            .unwrap();
        assert!(!svc.default_admin_password_unchanged().await.unwrap());

        let other = service().await;
        other.register("alice", PW.into()).await.unwrap();
        assert_eq!(other.create_default_admin().await.unwrap(), None);
    }

    #[tokio::test]
    async fn register_then_sign_in() {
        let svc = service().await;
        let (user, token) = svc.register("Alice", PW.into()).await.unwrap();
        assert_eq!(svc.authenticate(&token).await.unwrap().unwrap().id, user.id);

        let (again, _) = svc.sign_in("alice", PW.into()).await.unwrap();
        assert_eq!(again.id, user.id);

        assert!(matches!(
            svc.register("ALICE", PW.into()).await,
            Err(AccountError::UsernameTaken)
        ));
        assert!(matches!(
            svc.sign_in("alice", "nope nope".into()).await,
            Err(AccountError::WrongCredentials)
        ));
        assert!(matches!(
            svc.sign_in("nobody", PW.into()).await,
            Err(AccountError::WrongCredentials)
        ));
    }

    #[tokio::test]
    async fn tokens_and_csrf() {
        let svc = service().await;
        let (alice, token) = svc.register("alice", PW.into()).await.unwrap();
        // the key is kept: a restarted server still knows the session
        let restarted = AccountService::new(svc.store.pool().clone());
        assert_eq!(
            restarted.authenticate(&token).await.unwrap().unwrap().id,
            alice.id
        );
        // another site's key
        let other = service().await;
        other.register("alice", PW.into()).await.unwrap();
        assert!(other.authenticate(&token).await.unwrap().is_none());
        assert!(
            svc.authenticate(&SessionToken::from_cookie("junk".into()))
                .await
                .unwrap()
                .is_none()
        );

        let csrf = svc.csrf_token(&token).await.unwrap();
        assert!(svc.check_csrf(&token, &csrf).await.unwrap());
        assert!(!other.check_csrf(&token, &csrf).await.unwrap());
        assert!(!svc.check_csrf(&token, "").await.unwrap());
    }

    #[tokio::test]
    async fn change_username() {
        let svc = service().await;
        let (alice, _) = svc.register("alice", PW.into()).await.unwrap();
        svc.register("bob", PW.into()).await.unwrap();

        assert!(matches!(
            svc.change_username(&alice, "BOB").await,
            Err(AccountError::UsernameTaken)
        ));
        svc.change_username(&alice, "alicia").await.unwrap();
        assert!(svc.sign_in("alicia", PW.into()).await.is_ok());
    }

    #[tokio::test]
    async fn change_password_ends_other_sessions() {
        let svc = service().await;
        let (user, here) = svc.register("alice", PW.into()).await.unwrap();
        let (_, other) = svc.sign_in("alice", PW.into()).await.unwrap();

        assert!(matches!(
            svc.change_password(&user, "wrong pass".into(), "new password".into())
                .await,
            Err(AccountError::WrongPassword)
        ));
        assert!(svc.authenticate(&other).await.unwrap().is_some());
        let fresh = svc
            .change_password(&user, PW.into(), "new password".into())
            .await
            .unwrap();

        assert!(svc.authenticate(&fresh).await.unwrap().is_some());
        assert!(svc.authenticate(&here).await.unwrap().is_none());
        assert!(svc.authenticate(&other).await.unwrap().is_none());
        assert!(svc.sign_in("alice", PW.into()).await.is_err());
        assert!(svc.sign_in("alice", "new password".into()).await.is_ok());
    }

    #[tokio::test]
    async fn delete_account_needs_password() {
        let svc = service().await;
        let (user, token) = svc.register("alice", PW.into()).await.unwrap();

        assert!(matches!(
            svc.delete_account(&user, "wrong pass".into()).await,
            Err(AccountError::WrongPassword)
        ));
        svc.delete_account(&user, PW.into()).await.unwrap();

        assert!(svc.authenticate(&token).await.unwrap().is_none());
        assert!(svc.register("alice", PW.into()).await.is_ok());
    }

    #[tokio::test]
    async fn new_users_are_not_admins() {
        let svc = service().await;
        svc.create_default_admin().await.unwrap();
        let (alice, token) = svc.register("alice", PW.into()).await.unwrap();
        assert_eq!(alice.role, Role::User);
        let alice = svc.authenticate(&token).await.unwrap().unwrap();
        assert!(!alice.is_admin());
    }

    #[tokio::test]
    async fn only_admins_manage_roles() {
        let svc = service().await;
        svc.create_default_admin().await.unwrap();
        let (admin, _) = svc.sign_in("admin", "admin".into()).await.unwrap();
        let (alice, alice_token) = svc.register("alice", PW.into()).await.unwrap();
        let (bob, _) = svc.register("bob", PW.into()).await.unwrap();

        assert!(matches!(
            svc.users(&alice, 0).await,
            Err(AccountError::NotFound)
        ));
        assert!(matches!(
            svc.set_role(&alice, alice.id, Role::Admin).await,
            Err(AccountError::NotFound)
        ));
        let names: Vec<_> = svc
            .users(&admin, 0)
            .await
            .unwrap()
            .users
            .into_iter()
            .map(|u| u.username.to_string())
            .collect();
        assert_eq!(names, ["bob", "alice", "admin"]);

        svc.set_role(&admin, alice.id, Role::Admin).await.unwrap();
        let alice = svc.authenticate(&alice_token).await.unwrap().unwrap();
        assert!(alice.is_admin());
        svc.set_role(&alice, bob.id, Role::Admin).await.unwrap();
        svc.set_role(&alice, bob.id, Role::User).await.unwrap();
        assert!(matches!(
            svc.set_role(&admin, UserId(999), Role::Admin).await,
            Err(AccountError::NotFound)
        ));
    }

    #[tokio::test]
    async fn users_come_in_pages() {
        let svc = service().await;
        svc.create_default_admin().await.unwrap();
        let (admin, _) = svc.sign_in("admin", "admin".into()).await.unwrap();
        // straight to the store: hashing 120 passwords is slow and beside the point
        let hash = admin.password_hash.clone();
        for i in 0..119 {
            let name = Username::parse(&format!("user{i}")).unwrap();
            svc.store
                .insert_user(&name, &hash, Role::User)
                .await
                .unwrap();
        }
        let names = |page: &UserPage| -> Vec<String> {
            page.users.iter().map(|u| u.username.to_string()).collect()
        };

        let first = svc.users(&admin, 0).await.unwrap();
        assert_eq!((first.page, first.pages, first.users.len()), (0, 3, 50));
        assert_eq!(names(&first)[0], "user118");
        let last = svc.users(&admin, 2).await.unwrap();
        assert_eq!(last.users.len(), 20);
        assert_eq!(names(&last).last().unwrap(), "admin");
        // past the end: the last page
        let past = svc.users(&admin, 99).await.unwrap();
        assert_eq!((past.page, names(&past)), (2, names(&last)));
    }

    #[tokio::test]
    async fn admins_create_users() {
        let svc = service().await;
        svc.create_default_admin().await.unwrap();
        let (admin, _) = svc.sign_in("admin", "admin".into()).await.unwrap();
        let (alice, _) = svc.register("alice", PW.into()).await.unwrap();

        assert!(matches!(
            svc.create_user(&alice, "bob", PW.into(), Role::User).await,
            Err(AccountError::NotFound)
        ));
        assert!(matches!(
            svc.create_user(&admin, "ALICE", PW.into(), Role::User)
                .await,
            Err(AccountError::UsernameTaken)
        ));
        assert!(matches!(
            svc.create_user(&admin, "bob", "short".into(), Role::User)
                .await,
            Err(AccountError::InvalidPassword)
        ));
        let bob = svc
            .create_user(&admin, "bob", PW.into(), Role::Admin)
            .await
            .unwrap();
        assert_eq!(bob.role, Role::Admin);
        let (bob, _) = svc.sign_in("bob", PW.into()).await.unwrap();
        assert!(bob.is_admin());
    }

    #[tokio::test]
    async fn banned_users_are_signed_out_and_kept_out() {
        let svc = service().await;
        svc.create_default_admin().await.unwrap();
        let (admin, admin_token) = svc.sign_in("admin", "admin".into()).await.unwrap();
        let (alice, alice_token) = svc.register("alice", PW.into()).await.unwrap();

        assert!(matches!(
            svc.set_role(&alice, admin.id, Role::Banned).await,
            Err(AccountError::NotFound)
        ));
        assert!(matches!(
            svc.set_role(&admin, admin.id, Role::Banned).await,
            Err(AccountError::DemoteSelf)
        ));
        svc.set_role(&admin, alice.id, Role::Banned).await.unwrap();
        assert!(svc.authenticate(&alice_token).await.unwrap().is_none());
        assert!(matches!(
            svc.sign_in("alice", PW.into()).await,
            Err(AccountError::Banned)
        ));
        // a wrong password does not tell the ban apart
        assert!(matches!(
            svc.sign_in("alice", "wrong pass".into()).await,
            Err(AccountError::WrongCredentials)
        ));
        assert!(svc.authenticate(&admin_token).await.unwrap().is_some());

        svc.set_role(&admin, alice.id, Role::User).await.unwrap();
        // the old session stays ended
        assert!(svc.authenticate(&alice_token).await.unwrap().is_none());
        assert!(svc.sign_in("alice", PW.into()).await.is_ok());

        // banning the last admin is demoting them
        assert!(matches!(
            svc.store.set_role(admin.id, Role::Banned).await,
            Err(AccountError::LastAdmin)
        ));
    }

    #[tokio::test]
    async fn site_keeps_an_admin() {
        let svc = service().await;
        svc.create_default_admin().await.unwrap();
        let (admin, _) = svc.sign_in("admin", "admin".into()).await.unwrap();
        let (alice, _) = svc.register("alice", PW.into()).await.unwrap();

        assert!(matches!(
            svc.set_role(&admin, admin.id, Role::User).await,
            Err(AccountError::DemoteSelf)
        ));
        assert!(matches!(
            svc.delete_account(&admin, "admin".into()).await,
            Err(AccountError::LastAdmin)
        ));
        // the store guard holds even past the service's own check
        assert!(matches!(
            svc.store.set_role(admin.id, Role::User).await,
            Err(AccountError::LastAdmin)
        ));

        svc.set_role(&admin, alice.id, Role::Admin).await.unwrap();
        svc.delete_account(&admin, "admin".into()).await.unwrap();
        assert!(svc.sign_in("admin", "admin".into()).await.is_err());
    }
}
