use crate::ui::auth::use_auth;
use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    let auth = use_auth();
    view! {
        <section class="home card card--intro">
            <h1 class="home__title">"Ask people questions."</h1>
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    match auth.user.await {
                        Ok(Some(user)) => view! {
                            <p class="home__text">
                                "Signed in as " <strong>{user.username}</strong> ". Surveys coming soon."
                            </p>
                        }.into_any(),
                        _ => view! {
                            <p class="home__text">
                                "Make a survey, share the link, read the answers. "
                                <a href="/sign-up">"Create an account"</a> " to start."
                            </p>
                        }.into_any(),
                    }
                })}
            </Transition>
        </section>
    }
}
