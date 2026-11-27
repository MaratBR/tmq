//! Server-only code. One module per bounded context.

pub mod accounts;
pub mod crypto;
pub mod db;

use accounts::AccountService;

/// Shared server state, given to every request via Leptos context.
#[derive(Clone)]
pub struct AppState {
    pub accounts: AccountService,
    /// Mark session cookie `Secure` (https only; localhost is exempt).
    pub cookie_secure: bool,
}
