use super::auth::{CsrfField, use_auth};
use super::lang_picker::{LangPicker, texts};
use super::mode_switch::ModeSwitch;
use super::site::use_site;
use leptos::prelude::*;

#[component]
pub fn Header(
    /// The next page is loading: show the progress bar.
    routing: ReadSignal<bool>,
) -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    let site = use_site();
    view! {
        <header class="header">
            {move || routing.get().then(|| view! { <div class="header__progress" aria-hidden="true"></div> })}
            <a href="/" class="header__brand">{move || site.name.get()}</a>
            <nav class="header__nav">
                <Transition fallback=|| ()>
                    {move || Suspend::new(async move {
                        match auth.user.await {
                            Ok(Some(user)) => {
                                let initial = user.username.chars().next().unwrap_or('?').to_uppercase().to_string();
                                view! {
                                    <a href="/surveys" class="header__link">
                                        {icon(SURVEYS)}
                                        <span class="header__label header__label--wide">{t.my_surveys}</span>
                                    </a>
                                    {user.admin.then(|| view! {
                                        <a href="/admin" class="header__link">
                                            {icon(ADMIN)}
                                            <span class="header__label header__label--wide">{t.admin}</span>
                                        </a>
                                    })}
                                    <a href="/account" class="header__account">
                                        <span class="header__avatar" aria-hidden="true">{initial}</span>
                                        <span class="header__username header__label--wide">{user.username}</span>
                                    </a>
                                    <ActionForm action=auth.sign_out attr:class="header__form">
                                        <CsrfField/>
                                        <button type="submit" class="header__link">
                                            {icon(SIGN_OUT)}
                                            <span class="header__label header__label--wide">{t.sign_out}</span>
                                        </button>
                                    </ActionForm>
                                }.into_any()
                            }
                            _ => view! {
                                <a href="/sign-in" class="header__link">
                                    {icon(SIGN_IN)}<span class="header__label">{t.sign_in}</span>
                                </a>
                                <a href="/sign-up" class="header__link">
                                    {icon(SIGN_UP)}<span class="header__label">{t.sign_up}</span>
                                </a>
                            }.into_any(),
                        }
                    })}
                </Transition>
                <div class="header__tools">
                    <LangPicker/>
                    <ModeSwitch/>
                </div>
            </nav>
        </header>
    }
}

/// Header link glyphs, drawn on a 16px grid like the tool icons.
const ADMIN: &str = "M2.5 4.5h6M11.5 4.5h2M2.5 11.5h2M7.5 11.5h6M11.5 4.5a1.5 1.5 0 1 1-3 0a1.5 1.5 0 1 1 3 0M7.5 11.5a1.5 1.5 0 1 1-3 0a1.5 1.5 0 1 1 3 0";
const SURVEYS: &str = "M2.5 3h11v10h-11zM5 6h6M5 8.5h6M5 11h3.5";
const SIGN_OUT: &str = "M6.5 2.5h-3v11h3M10 5l3 3-3 3M13 8H6.5";
const SIGN_IN: &str = "M9.5 2.5h3v11h-3M6 5l3 3-3 3M9 8H2.5";
const SIGN_UP: &str = "M8.5 5.5a2.5 2.5 0 1 1-5 0a2.5 2.5 0 1 1 5 0M1.75 13.5c.5-2.5 2.2-3.75 4.25-3.75s3.75 1.25 4.25 3.75M12.5 5v4M10.5 7h4";

fn icon(path: &'static str) -> impl IntoView {
    view! {
        <svg class="header__icon" width="16" height="16" viewBox="0 0 16 16" fill="none"
            stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"
            aria-hidden="true">
            <path d=path></path>
        </svg>
    }
}
