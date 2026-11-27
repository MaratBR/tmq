use leptos::prelude::*;

#[component]
pub fn SurveyDonePage() -> impl IntoView {
    view! {
        <section class="notice card card--intro">
            <h1 class="notice__title">"Thank you."</h1>
            <p class="notice__text">"Your answers were sent."</p>
        </section>
    }
}
