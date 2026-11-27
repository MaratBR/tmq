//! Leptos ui: shell, routes, shared state.

mod answered;
mod auth;
mod draft;
mod form;
mod header;
mod lang_picker;
mod markdown;
mod mode_switch;
mod pages;
mod question;

use auth::Auth;
use header::Header;
use leptos::prelude::*;
use leptos_meta::{Html, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_query_map;
use leptos_router::path;
use pages::{AccountPage, HomePage, SignInPage, SignUpPage, SurveyDonePage, SurveyPage};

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
    let t = lang.texts();

    view! {
        <Html {..} lang=lang.code()/>
        <Stylesheet id="leptos" href="/pkg/tmq.css"/>
        <Title text="tmq"/>
        <Router>
            <Layout>
                <Routes fallback=move || view! { <p class="page__empty">{t.page_not_found}</p> }>
                    <Route path=path!("") view=HomePage/>
                    <Route path=path!("sign-in") view=SignInPage/>
                    <Route path=path!("sign-up") view=SignUpPage/>
                    <Route path=path!("account") view=AccountPage/>
                    <Route path=path!("s/:key") view=SurveyPage/>
                    <Route path=path!("s/:key/done") view=SurveyDonePage/>
                </Routes>
            </Layout>
        </Router>
    }
}

/// Header and page frame. Focus mode drops the header and most of the margins.
#[component]
fn Layout(children: Children) -> impl IntoView {
    let focus = focus_mode();
    view! {
        {(!focus).then(|| view! { <Header/> })}
        <main class="page" class:page--focus=focus>{children()}</main>
    }
}

/// `?focus=1`: just the page content, e.g. a survey embedded in an iframe.
/// Read once per page load.
pub fn focus_mode() -> bool {
    use_query_map().with_untracked(|q| q.get_str("focus") == Some("1"))
}
