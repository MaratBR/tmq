use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub username: String,
}

#[cfg(feature = "ssr")]
pub use server::AppState;

#[server]
pub async fn current_user() -> Result<Option<User>, ServerFnError> {
    let state = server::state()?;
    let Some(token) = server::session_token().await? else {
        return Ok(None);
    };
    let now = server::now();
    sqlx::query_as::<_, (i64, String)>(
        "SELECT u.id, u.username FROM sessions s JOIN users u ON u.id = s.user_id
         WHERE s.token_hash = ? AND s.expires_at > ?",
    )
    .bind(server::hash_token(&token))
    .bind(now)
    .fetch_optional(&state.pool)
    .await
    .map(|row| row.map(|(id, username)| User { id, username }))
    .map_err(server::internal)
}

#[server]
pub async fn sign_up(username: String, password: String) -> Result<(), ServerFnError> {
    let state = server::state()?;
    let username = username.trim();
    server::validate_username(username)?;
    server::validate_password(&password)?;

    let hash = server::hash_password(password).await?;
    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO users (username, password_hash) VALUES (?, ?) RETURNING id",
    )
    .bind(username)
    .bind(hash)
    .fetch_one(&state.pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref d) if d.is_unique_violation() => {
            ServerFnError::new("That username is taken.")
        }
        e => server::internal(e),
    })?;

    server::start_session(&state, id).await?;
    leptos_axum::redirect("/");
    Ok(())
}

#[server]
pub async fn sign_in(username: String, password: String) -> Result<(), ServerFnError> {
    let state = server::state()?;
    let bad = || ServerFnError::new("Wrong username or password.");
    if password.chars().count() > server::PASSWORD_MAX {
        return Err(bad());
    }

    let row = sqlx::query_as::<_, (i64, String)>(
        "SELECT id, password_hash FROM users WHERE username = ?",
    )
    .bind(username.trim())
    .fetch_optional(&state.pool)
    .await
    .map_err(server::internal)?;
    let Some((id, hash)) = row else {
        return Err(bad());
    };
    if !server::verify_password(password, hash).await? {
        return Err(bad());
    }

    server::start_session(&state, id).await?;
    leptos_axum::redirect("/");
    Ok(())
}

#[server]
pub async fn sign_out() -> Result<(), ServerFnError> {
    let state = server::state()?;
    if let Some(token) = server::session_token().await? {
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(server::hash_token(&token))
            .execute(&state.pool)
            .await
            .map_err(server::internal)?;
    }
    server::set_cookie(server::session_cookie(&state, String::new(), 0))?;
    leptos_axum::redirect("/");
    Ok(())
}

#[cfg(feature = "ssr")]
mod server {
    use argon2::password_hash::{PasswordHasher, PasswordVerifier};
    use argon2::Argon2;
    use axum::http::{HeaderMap, HeaderValue, header};
    use cookie::{Cookie, SameSite};
    use leptos::prelude::*;
    use sha2::{Digest, Sha256};
    use sqlx::SqlitePool;

    const COOKIE_NAME: &str = "tmq_session";
    const SESSION_SECS: i64 = 60 * 60 * 24 * 30;
    pub const PASSWORD_MIN: usize = 8;
    pub const PASSWORD_MAX: usize = 128;

    #[derive(Clone)]
    pub struct AppState {
        pub pool: SqlitePool,
        pub cookie_secure: bool,
    }

    pub fn state() -> Result<AppState, ServerFnError> {
        use_context::<AppState>().ok_or_else(|| ServerFnError::new("app state missing"))
    }

    /// Log real cause, show user a generic message.
    pub fn internal(e: impl std::fmt::Display) -> ServerFnError {
        leptos::logging::error!("internal error: {e}");
        ServerFnError::new("Something went wrong. Try again.")
    }

    pub fn now() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock before 1970")
            .as_secs() as i64
    }

    pub fn validate_username(name: &str) -> Result<(), ServerFnError> {
        let ok_len = (3..=32).contains(&name.chars().count());
        let ok_chars = name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if ok_len && ok_chars {
            Ok(())
        } else {
            Err(ServerFnError::new(
                "Username must be 3–32 characters: letters, numbers, _ or -.",
            ))
        }
    }

    pub fn validate_password(pw: &str) -> Result<(), ServerFnError> {
        if (PASSWORD_MIN..=PASSWORD_MAX).contains(&pw.chars().count()) {
            Ok(())
        } else {
            Err(ServerFnError::new(format!(
                "Password must be {PASSWORD_MIN}–{PASSWORD_MAX} characters."
            )))
        }
    }

    // argon2 is CPU heavy: keep it off the async workers.
    pub async fn hash_password(pw: String) -> Result<String, ServerFnError> {
        tokio::task::spawn_blocking(move || {
            Argon2::default()
                .hash_password(pw.as_bytes())
                .map(|h| h.to_string())
        })
        .await
        .map_err(internal)?
        .map_err(internal)
    }

    pub async fn verify_password(pw: String, hash: String) -> Result<bool, ServerFnError> {
        tokio::task::spawn_blocking(move || {
            Argon2::default()
                .verify_password(pw.as_bytes(), hash.as_str())
                .is_ok()
        })
        .await
        .map_err(internal)
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    pub fn hash_token(token: &str) -> String {
        hex(&Sha256::digest(token.as_bytes()))
    }

    pub async fn session_token() -> Result<Option<String>, ServerFnError> {
        let headers: HeaderMap = leptos_axum::extract().await?;
        Ok(headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(Cookie::split_parse)
            .filter_map(Result::ok)
            .find(|c| c.name() == COOKIE_NAME)
            .map(|c| c.value().to_string()))
    }

    pub fn session_cookie(state: &AppState, value: String, max_age: i64) -> Cookie<'static> {
        Cookie::build((COOKIE_NAME, value))
            .path("/")
            .http_only(true)
            .same_site(SameSite::Lax)
            .secure(state.cookie_secure)
            .max_age(cookie::time::Duration::seconds(max_age))
            .build()
    }

    pub fn set_cookie(c: Cookie<'static>) -> Result<(), ServerFnError> {
        let value = HeaderValue::from_str(&c.to_string()).map_err(internal)?;
        expect_context::<leptos_axum::ResponseOptions>().append_header(header::SET_COOKIE, value);
        Ok(())
    }

    pub async fn start_session(state: &AppState, user_id: i64) -> Result<(), ServerFnError> {
        let mut raw = [0u8; 32];
        getrandom::fill(&mut raw).map_err(internal)?;
        let token = hex(&raw);
        let now = now();

        sqlx::query("DELETE FROM sessions WHERE expires_at <= ?")
            .bind(now)
            .execute(&state.pool)
            .await
            .map_err(internal)?;
        sqlx::query("INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (?, ?, ?)")
            .bind(hash_token(&token))
            .bind(user_id)
            .bind(now + SESSION_SECS)
            .execute(&state.pool)
            .await
            .map_err(internal)?;

        set_cookie(session_cookie(state, token, SESSION_SECS))
    }
}
