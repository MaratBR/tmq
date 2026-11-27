use crate::ui::lang_picker::texts;
use leptos::prelude::*;

#[component]
pub fn SurveyDonePage() -> impl IntoView {
    let t = texts();
    view! {
        <section class="notice card card--intro">
            <h1 class="notice__title">{t.thank_you}</h1>
            <p class="notice__text">{t.answers_sent}</p>
        </section>
    }
}
