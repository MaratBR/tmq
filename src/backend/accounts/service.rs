//! Account use cases. Entry point for the api layer.

use super::error::AccountError;
use super::session::{SESSION_TTL_SECS, SessionToken};
use super::store::AccountStore;
use super::user::{Password, Role, User, UserId, Username};
use sqlx::SqlitePool;

/// First account on an empty database. Its password skips the policy so
/// the first sign-in is easy; it must be changed after.
pub const DEFAULT_ADMIN: &str = "admin";
const DEFAULT_ADMIN_PASSWORD: &str = "admin";

#[derive(Clone)]
pub struct AccountService {
    store: AccountStore,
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
        let username = Username::parse(username)?;
        let hash = Password::parse(password)?.hash().await?;
        let id = self.store.insert_user(&username, &hash).await?;
        let token = self.open_session(id).await?;
        let user = User {
            id,
            username,
            role: Role::User,
            password_hash: hash,
        };
        Ok((user, token))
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
        let token = self.open_session(user.id).await?;
        Ok((user, token))
    }

    pub async fn sign_out(&self, token: &SessionToken) -> Result<(), AccountError> {
        self.store.delete_session(&token.hash()).await
    }

    /// User owning a live session, if any.
    pub async fn authenticate(&self, token: &SessionToken) -> Result<Option<User>, AccountError> {
        self.store.user_by_session(&token.hash(), now()).await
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

    /// Ends all other sessions of the user.
    pub async fn change_password(
        &self,
        user: &User,
        current_session: &SessionToken,
        current_password: String,
        new_password: String,
    ) -> Result<(), AccountError> {
        let new_password = Password::parse(new_password)?;
        self.confirm_password(user, current_password).await?;
        let hash = new_password.hash().await?;
        self.store
            .set_password(user.id, &hash, &current_session.hash())
            .await
    }

    /// The last admin cannot leave: `LastAdmin`.
    pub async fn delete_account(&self, user: &User, password: String) -> Result<(), AccountError> {
        self.confirm_password(user, password).await?;
        self.store.delete_user(user.id).await
    }

    /// Every user, oldest first. Admins only, else `NotFound`.
    pub async fn users(&self, actor: &User) -> Result<Vec<User>, AccountError> {
        require_admin(actor)?;
        self.store.users().await
    }

    /// Make a user admin or take it back. Admins only, else `NotFound`.
    /// An admin cannot demote themself, and the site keeps at least one admin.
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

    async fn open_session(&self, user: UserId) -> Result<SessionToken, AccountError> {
        let token = SessionToken::generate()?;
        let now = now();
        self.store
            .insert_session(&token.hash(), user, now, now + SESSION_TTL_SECS)
            .await?;
        Ok(token)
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

        let (admin, here) = svc.sign_in("admin", "admin".into()).await.unwrap();
        assert_eq!(admin.id, id);
        assert_eq!(admin.role, Role::Admin);
        assert!(svc.default_admin_password_unchanged().await.unwrap());
        svc.change_password(&admin, &here, "admin".into(), PW.into())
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
    async fn sign_out_ends_session() {
        let svc = service().await;
        let (_, token) = svc.register("alice", PW.into()).await.unwrap();
        svc.sign_out(&token).await.unwrap();
        assert!(svc.authenticate(&token).await.unwrap().is_none());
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
            svc.change_password(&user, &here, "wrong pass".into(), "new password".into())
                .await,
            Err(AccountError::WrongPassword)
        ));
        svc.change_password(&user, &here, PW.into(), "new password".into())
            .await
            .unwrap();

        assert!(svc.authenticate(&here).await.unwrap().is_some());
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
            svc.users(&alice).await,
            Err(AccountError::NotFound)
        ));
        assert!(matches!(
            svc.set_role(&alice, alice.id, Role::Admin).await,
            Err(AccountError::NotFound)
        ));
        let names: Vec<_> = svc
            .users(&admin)
            .await
            .unwrap()
            .into_iter()
            .map(|u| u.username.to_string())
            .collect();
        assert_eq!(names, ["admin", "alice", "bob"]);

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
