//! Server functions: the boundary between ui and backend.
//! Compiled on both sides; bodies run on the server only.

pub mod account;
pub mod admin;
pub mod appearance;
pub mod auth;
pub mod editor;
mod error;
pub mod language;
#[cfg(feature = "ssr")]
mod session;
pub mod site;
pub mod survey;

pub use error::ApiError;

use serde::{Deserialize, Serialize};

/// What the ui knows about the signed-in user.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserView {
    pub username: String,
    /// Role admin: may open the admin page.
    pub admin: bool,
}

#[cfg(feature = "ssr")]
impl From<crate::backend::accounts::User> for UserView {
    fn from(user: crate::backend::accounts::User) -> Self {
        Self {
            admin: user.is_admin(),
            username: user.username.to_string(),
        }
    }
}
