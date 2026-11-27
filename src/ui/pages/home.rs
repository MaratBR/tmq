use crate::ui::auth::use_auth;
use crate::ui::lang_picker::texts;
use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    view! {
        <section class="home card card--intro">
            <h1 class="home__title">{t.home_title}</h1>
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    match auth.user.await {
                        Ok(Some(user)) => view! {
                            <p class="home__text">
                                {t.home_signed_in_before} <strong>{user.username}</strong> {t.home_signed_in_after}
                            </p>
                        }.into_any(),
                        _ => view! {
                            <p class="home__text">
                                {t.home_pitch}
                                <a href="/sign-up">{t.home_create_account}</a> {t.home_to_start}
                            </p>
                        }.into_any(),
                    }
                })}
            </Transition>
        </section>
    }
}
