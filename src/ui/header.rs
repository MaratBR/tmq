use super::auth::use_auth;
use super::mode_switch::ModeSwitch;
use leptos::prelude::*;

#[component]
pub fn Header() -> impl IntoView {
    let auth = use_auth();
    view! {
        <header class="header">
            <a href="/" class="header__brand">"tmq"</a>
            <nav class="header__nav">
                <Transition fallback=|| ()>
                    {move || Suspend::new(async move {
                        match auth.user.await {
                            Ok(Some(user)) => view! {
                                <a href="/account" class="header__link">{user.username}</a>
                                <ActionForm action=auth.sign_out attr:class="header__form">
                                    <button type="submit" class="button button--link">"Sign out"</button>
                                </ActionForm>
                            }.into_any(),
                            _ => view! {
                                <a href="/sign-in" class="header__link">"Sign in"</a>
                                <a href="/sign-up" class="header__link">"Sign up"</a>
                            }.into_any(),
                        }
                    })}
                </Transition>
                <ModeSwitch/>
            </nav>
        </header>
    }
}
