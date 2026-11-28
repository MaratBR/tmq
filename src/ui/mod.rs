//! Leptos ui: shell, routes, shared state.

mod answered;
mod auth;
mod color_picker;
mod draft;
mod form;
mod header;
mod lang_picker;
mod markdown;
mod mode_switch;
mod pages;
mod question;
mod sign_in_prompt;
mod site;
mod survey_editor;

use auth::Auth;
use header::Header;
use leptos::prelude::*;
use leptos_meta::{Html, Meta, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::components::{ParentRoute, Route, Router, Routes};
use leptos_router::hooks::use_query_map;
use leptos_router::{SsrMode, path};
use pages::{
    AccountPage, AdminLayout, AdminOverviewPage, AdminSettingsPage, AdminUsersPage, EditSurveyPage,
    HomePage, MySurveysPage, NewSurveyPage, SignInPage, SignUpPage, SurveyDonePage, SurveyPage,
};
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
    // true while the next page loads; the router keeps the current one until then
    let (routing, set_routing) = signal(false);

    view! {
        <Html {..} lang=lang.code() data-theme=move || site.theme.get()
            style=move || site::color_style(&site.primary_color.get())/>
        <Stylesheet id="leptos" href="/pkg/tmq.css"/>
        <Title text=move || site.name.get()/>
        // read back by the client, see `site.rs`
        <Meta name="application-name" content=move || site.name.get()/>
        <Meta name="theme-color" content=move || site.primary_color.get()/>
        <Router set_is_routing=set_routing>
            <Layout routing>
                <Routes fallback=move || view! { <p class="page__empty">{t.page_not_found}</p> }>
                    <Route path=path!("") view=HomePage/>
                    <Route path=path!("sign-in") view=SignInPage/>
                    <Route path=path!("sign-up") view=SignUpPage/>
                    <Route path=path!("account") view=AccountPage/>
                    // async: the not-found status for non-admins is set before headers go out
                    <ParentRoute path=path!("admin") view=AdminLayout ssr=SsrMode::Async>
                        <Route path=path!("") view=AdminOverviewPage ssr=SsrMode::Async/>
                        <Route path=path!("settings") view=AdminSettingsPage ssr=SsrMode::Async/>
                        <Route path=path!("users") view=AdminUsersPage ssr=SsrMode::Async/>
                    </ParentRoute>
                    <Route path=path!("surveys") view=MySurveysPage/>
                    <Route path=path!("surveys/new") view=NewSurveyPage/>
                    <Route path=path!("surveys/:key/edit") view=EditSurveyPage/>
                    <Route path=path!("s/:key") view=SurveyPage/>
                    <Route path=path!("s/:key/done") view=SurveyDonePage/>
                </Routes>
            </Layout>
        </Router>
    }
}

/// Header and page frame. Focus mode drops the header and most of the margins.
#[component]
fn Layout(
    /// The next page is loading.
    routing: ReadSignal<bool>,
    children: Children,
) -> impl IntoView {
    let focus = focus_mode();
    view! {
        {(!focus).then(|| view! { <Header routing/> })}
        <main class="page" class:page--focus=focus aria-busy=move || routing.get().then_some("true")>
            {children()}
        </main>
    }
}

/// `?focus=1`: just the page content, e.g. a survey embedded in an iframe.
/// Read once per page load.
pub fn focus_mode() -> bool {
    use_query_map().with_untracked(|q| q.get_str("focus") == Some("1"))
}
