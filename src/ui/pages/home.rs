use crate::ui::auth::use_auth;
use crate::ui::lang_picker::texts;
use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    let points = t
        .home_points
        .into_iter()
        .map(|(title, text)| {
            view! {
                <li class="home__point card">
                    <h2 class="home__point-title">{title}</h2>
                    <p class="home__point-text">{text}</p>
                </li>
            }
        })
        .collect_view();
    view! {
        <section class="home card card--intro">
            <h1 class="home__title">{t.home_title}</h1>
            <p class="home__lead">{t.home_lead}</p>
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    match auth.user.await {
                        Ok(Some(user)) => view! {
                            <p class="home__text">
                                {t.home_signed_in_before} <strong>{user.username}</strong> {t.home_signed_in_after}
                            </p>
                            <div class="home__actions">
                                <a href="/surveys" class="button button--primary">{t.home_my_surveys}</a>
                            </div>
                        }.into_any(),
                        _ => view! {
                            <div class="home__actions">
                                <a href="/sign-up" class="button button--primary">{t.home_create_account}</a>
                                <a href="/sign-in" class="button button--secondary">{t.sign_in}</a>
                            </div>
                        }.into_any(),
                    }
                })}
            </Transition>
        </section>
        <ul class="home__points">{points}</ul>
    }
}
