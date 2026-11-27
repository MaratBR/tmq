use super::auth::use_auth;
use super::lang_picker::{LangPicker, texts};
use super::mode_switch::ModeSwitch;
use super::site::use_site;
use leptos::prelude::*;

#[component]
pub fn Header() -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    let site = use_site();
    view! {
        <header class="header">
            <a href="/" class="header__brand">{move || site.name.get()}</a>
            <nav class="header__nav">
                <Transition fallback=|| ()>
                    {move || Suspend::new(async move {
                        match auth.user.await {
                            Ok(Some(user)) => view! {
                                {user.admin.then(|| view! {
                                    <a href="/admin" class="header__link">{t.admin}</a>
                                })}
                                <a href="/account" class="header__link">{user.username}</a>
                                <ActionForm action=auth.sign_out attr:class="header__form">
                                    <button type="submit" class="button button--link">{t.sign_out}</button>
                                </ActionForm>
                            }.into_any(),
                            _ => view! {
                                <a href="/sign-in" class="header__link">{t.sign_in}</a>
                                <a href="/sign-up" class="header__link">{t.sign_up}</a>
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
