use crate::api::survey::{SubmitSurvey, SurveyView, get_survey, submit_survey};
use crate::ui::draft;
use crate::ui::form::FormStatus;
use crate::ui::markdown;
use crate::ui::question::Question;
use leptos::html;
use leptos::prelude::*;
use leptos::server_fn::ServerFn;
use leptos::web_sys::FormData;
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

#[component]
pub fn SurveyPage() -> impl IntoView {
    let params = use_params_map();
    let survey = Resource::new(
        move || params.read().get("key").unwrap_or_default(),
        get_survey,
    );
    view! {
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                match survey.await {
                    Ok(survey) => view! { <SurveyForm survey/> }.into_any(),
                    Err(e) => view! { <p class="page__empty">{e.to_string()}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}

/// Posts multipart to the server fn: natively before hydration, from FormData after.
/// After hydration, answers are kept as a draft in this browser until sent.
#[component]
fn SurveyForm(survey: SurveyView) -> impl IntoView {
    let key = StoredValue::new(survey.key.clone());
    let action = Action::new_local(move |data: &FormData| {
        let submit = submit_survey(data.clone().into());
        async move {
            let result = submit.await;
            if result.is_ok() {
                key.with_value(|k| draft::clear(k));
            }
            result
        }
    });
    let form = NodeRef::<html::Form>::new();
    Effect::new(move || {
        if let Some(form) = form.get() {
            key.with_value(|k| draft::restore(k, &form));
        }
    });
    let on_edit = move |ev: leptos::ev::Event| {
        if let Some(form) = form.get_untracked() {
            key.with_value(|k| draft::save(k, &form, &ev));
        }
    };
    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let Some(data) = form.get().and_then(|f| FormData::new_with_form(&f).ok()) else {
            return;
        };
        action.dispatch_local(data);
    };
    let sections = survey
        .sections
        .into_iter()
        .enumerate()
        .map(|(i, section)| {
            view! {
                <section class="survey__section">
                    <div class="survey__section-head">
                        <span class="survey__number" aria-hidden="true">{i + 1}</span>
                        <div class="survey__section-intro markdown"
                            inner_html=markdown::to_html(&section.description)></div>
                    </div>
                    {section.questions.into_iter().map(|question| view! { <Question question/> }).collect_view()}
                </section>
            }
        })
        .collect_view();

    let url = <SubmitSurvey as ServerFn>::url();
    view! {
        <Title text=survey.name.clone()/>
        <form node_ref=form class="survey" method="post" action=url
            enctype="multipart/form-data" on:submit=on_submit on:input=on_edit on:change=on_edit>
            <input type="hidden" name="key" value=survey.key/>
            {survey.answered_before.then(|| view! {
                <p class="survey__repeat" role="note">
                    <svg class="survey__repeat-icon" width="20" height="20" viewBox="0 0 16 16" fill="none"
                        stroke="currentColor" stroke-width="1.75" stroke-linejoin="round" aria-hidden="true">
                        <path d="M8 1.75 14.75 14H1.25z"></path><path d="M8 6.5v3.25M8 11.75v.5"></path>
                    </svg>
                    "You already sent answers to this survey from this browser. Sending again adds a second response."
                </p>
            })}
            <header class="survey__intro card card--intro">
                <h1 class="survey__title">{survey.name}</h1>
                <div class="survey__description markdown"
                    inner_html=markdown::to_html(&survey.description)></div>
                <p class="survey__note">"All questions are required unless marked optional."</p>
            </header>
            {sections}
            <footer class="survey__footer">
                <FormStatus result=action.value()/>
                <button type="submit" class="button button--primary"
                    disabled=move || action.pending().get()>"Submit"</button>
                <p class="survey__note">"Never submit passwords through this form."</p>
            </footer>
        </form>
    }
}
