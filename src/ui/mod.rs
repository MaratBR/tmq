//! Leptos ui: shell, routes, shared state.

mod auth;
mod draft;
mod form;
mod header;
mod markdown;
mod mode_switch;
mod pages;
mod question;

use auth::Auth;
use header::Header;
use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use pages::{AccountPage, HomePage, SignInPage, SignUpPage, SurveyDonePage, SurveyPage};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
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
    provide_context(Auth::new());

    view! {
        <Stylesheet id="leptos" href="/pkg/tmq.css"/>
        <Title text="tmq"/>
        <Router>
            <Header/>
            <main class="page">
                <Routes fallback=|| view! { <p class="page__empty">"Page not found."</p> }>
                    <Route path=path!("") view=HomePage/>
                    <Route path=path!("sign-in") view=SignInPage/>
                    <Route path=path!("sign-up") view=SignUpPage/>
                    <Route path=path!("account") view=AccountPage/>
                    <Route path=path!("s/:key") view=SurveyPage/>
                    <Route path=path!("s/:key/done") view=SurveyDonePage/>
                </Routes>
            </main>
        </Router>
    }
}
