//! Leptos ui: shell, routes, shared state.

mod auth;
mod draft;
mod form;
mod header;
mod lang_picker;
mod markdown;
mod mode_switch;
mod pages;
mod question;
mod site;

use auth::Auth;
use header::Header;
use leptos::prelude::*;
use leptos_meta::{Html, Meta, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::{SsrMode, path};
use pages::{AccountPage, AdminPage, HomePage, SignInPage, SignUpPage, SurveyDonePage, SurveyPage};
use site::Site;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        // `App` sets lang
        <html>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <link rel="icon" href="data:,"/>
                // latin text font, so the first paint is not in the fallback face
                <link rel="preload" href="/fonts/inter/inter-latin-wght-normal.woff2" r#as="font"
                    type="font/woff2" crossorigin=""/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    let lang = lang_picker::page_lang();
    provide_context(lang);
    provide_context(Auth::new());
    let site = Site::new();
    provide_context(site);
    let t = lang.texts();

    view! {
        <Html {..} lang=lang.code()/>
        <Stylesheet id="leptos" href="/pkg/tmq.css"/>
        <Title text=move || site.name.get()/>
        // read back by the client, see `site.rs`
        <Meta name="application-name" content=move || site.name.get()/>
        <Router>
            <Header/>
            <main class="page">
                <Routes fallback=move || view! { <p class="page__empty">{t.page_not_found}</p> }>
                    <Route path=path!("") view=HomePage/>
                    <Route path=path!("sign-in") view=SignInPage/>
                    <Route path=path!("sign-up") view=SignUpPage/>
                    <Route path=path!("account") view=AccountPage/>
                    // async: the not-found status for non-admins is set before headers go out
                    <Route path=path!("admin") view=AdminPage ssr=SsrMode::Async/>
                    <Route path=path!("s/:key") view=SurveyPage/>
                    <Route path=path!("s/:key/done") view=SurveyDonePage/>
                </Routes>
            </main>
        </Router>
    }
}
