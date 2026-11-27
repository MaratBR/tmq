use crate::api::survey::{SubmitSurvey, SurveyView, get_survey, submit_survey};
use crate::ui::draft;
use crate::ui::form::FormStatus;
use crate::ui::lang_picker::texts;
use crate::ui::markdown;
use crate::ui::question::{Missing, Question, lacks_answer};
use leptos::html;
use leptos::prelude::*;
use leptos::server_fn::ServerFn;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{FormData, HtmlElement, HtmlFormElement};
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

#[component]
pub fn SurveyPage() -> impl IntoView {
    let params = use_params_map();
    let survey = Resource::new(
        move || params.read().get("key").unwrap_or_default(),
        get_survey,
    );
    let t = texts();
    view! {
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                match survey.await {
                    Ok(survey) => view! { <SurveyForm survey/> }.into_any(),
                    Err(e) => view! { <p class="page__empty">{e.message(t)}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}

/// Posts multipart to the server fn: natively before hydration, from FormData after.
/// After hydration, answers are kept as a draft in this browser until sent.
#[component]
fn SurveyForm(survey: SurveyView) -> impl IntoView {
    let t = texts();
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
            // the page checks answers itself (`find_missing`) instead of the browser's popups
            form.set_no_validate(true);
            key.with_value(|k| draft::restore(k, &form));
        }
    });

    // Questions left unanswered at the last submit, highlighted and rechecked on each
    // edit; the submit button stays off until they are answered.
    let missing = RwSignal::new(Vec::<String>::new());
    provide_context(Missing(missing));
    let questions = StoredValue::new(
        survey
            .sections
            .iter()
            .flat_map(|s| s.questions.iter().cloned())
            .collect::<Vec<_>>(),
    );
    let find_missing = move |form: &HtmlFormElement| {
        let Ok(data) = FormData::new_with_form(form) else {
            return Vec::new();
        };
        questions.with_value(|qs| {
            qs.iter()
                .filter(|q| lacks_answer(q, &data))
                .map(|q| q.field())
                .collect()
        })
    };

    let on_edit = move |ev: leptos::ev::Event| {
        if let Some(form) = form.get_untracked() {
            key.with_value(|k| draft::save(k, &form, &ev));
            if !missing.with_untracked(Vec::is_empty) {
                missing.set(find_missing(&form));
            }
        }
    };
    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let Some(form) = form.get() else { return };
        let lacking = find_missing(&form);
        if let Some(first) = lacking.first() {
            if let Some(el) = form
                .query_selector(&format!("[name=\"{first}\"]"))
                .ok()
                .flatten()
                .and_then(|el| el.dyn_into::<HtmlElement>().ok())
            {
                _ = el.focus();
            }
            missing.set(lacking);
            return;
        }
        let Ok(data) = FormData::new_with_form(&form) else {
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
                    {t.answered_before}
                </p>
            })}
            <header class="survey__intro card card--intro">
                <h1 class="survey__title">{survey.name}</h1>
                <div class="survey__description markdown"
                    inner_html=markdown::to_html(&survey.description)></div>
                <p class="survey__note">{t.required_note}</p>
            </header>
            {sections}
            <footer class="survey__footer">
                <FormStatus result=action.value()/>
                <p class="form__error" role="alert" hidden=move || missing.with(Vec::is_empty)>
                    {t.answer_missing}
                </p>
                <button type="submit" class="button button--primary"
                    disabled=move || action.pending().get() || !missing.with(Vec::is_empty)>
                    {t.submit}
                </button>
                <p class="survey__note">{t.no_passwords}</p>
            </footer>
        </form>
    }
}
