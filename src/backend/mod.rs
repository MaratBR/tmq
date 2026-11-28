//! Server-only code. One module per bounded context.

pub mod accounts;
pub mod bootstrap;
pub mod color;
pub mod config;
pub mod crypto;
pub mod db;
pub mod files;
pub mod page_cache;
pub mod site;
pub mod surveys;

use accounts::AccountService;
use site::SiteService;
use surveys::SurveyService;

/// Shared server state, given to every request via Leptos context.
#[derive(Clone)]
pub struct AppState {
    pub accounts: AccountService,
    pub surveys: SurveyService,
    /// Site settings; `site.get()` reads them without a query.
    pub site: SiteService,
    /// Mark session cookie `Secure` (https only; localhost is exempt).
    pub cookie_secure: bool,
    /// Interface language when neither the browser's cookie nor its `Accept-Language` picks one.
    pub default_lang: crate::i18n::Lang,
}
