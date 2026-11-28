use crate::api::admin::{DATABASE_PATH, admin_counts};
use crate::ui::lang_picker::texts;
use leptos::prelude::*;

/// Site counts and the database download.
#[component]
pub fn AdminOverviewPage() -> impl IntoView {
    let t = texts();
    let counts = Resource::new(|| (), |_| admin_counts());
    view! {
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                let counts = match counts.await {
                    Ok(counts) => counts,
                    Err(e) => return view! { <p class="page__empty">{e.message(t)}</p> }.into_any(),
                };
                let stats = [
                    (counts.users, t.count_users),
                    (counts.surveys, t.count_surveys),
                    (counts.responses, t.count_responses),
                ]
                .map(|(n, label)| {
                    view! {
                        <li class="admin__stat card">
                            <span class="admin__stat-value">{n}</span>
                            <span class="admin__stat-label">{label}</span>
                        </li>
                    }
                });
                view! {
                    <h1 class="admin__title">{t.admin_overview}</h1>
                    <ul class="admin__stats">{stats}</ul>
                    <section class="admin__section card">
                        <h2 class="admin__heading">{t.database}</h2>
                        <p class="admin__text">{t.database_hint}</p>
                        // a file, not a page: the router leaves `download` links to the browser
                        <a class="button button--secondary admin__download" href=DATABASE_PATH
                            download="">{t.download_database}</a>
                    </section>
                }
                .into_any()
            })}
        </Transition>
    }
}
