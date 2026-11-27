use crate::api::survey::{SubmitSurvey, SurveyView, get_survey, submit_survey};
use crate::ui::answered;
use crate::ui::draft;
use crate::ui::focus_mode;
use crate::ui::form::FormStatus;
use crate::ui::lang_picker::texts;
use crate::ui::markdown;
use crate::ui::question::{Missing, Question, lacks_answer};
use crate::ui::site::color_style;
use leptos::html;
use leptos::prelude::*;
use leptos::server_fn::ServerFn;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{FormData, HtmlElement, HtmlFormElement};
use leptos_meta::Title;
use leptos_router::hooks::{use_params_map, use_query_map};

/// How much of a survey shows at once, from `?mode=`.
#[derive(Clone, Copy, PartialEq)]
enum Paging {
    /// Everything on one page (default).
    All,
    /// `sectioned`: one section at a time.
    Sections,
    /// `slides`: one question at a time.
    Questions,
}

impl Paging {
    fn from_query(mode: Option<&str>) -> Self {
        match mode {
            Some("sectioned") => Paging::Sections,
            Some("slides") => Paging::Questions,
            _ => Paging::All,
        }
    }
}

#[component]
pub fn SurveyPage() -> impl IntoView {
    let params = use_params_map();
    let query = use_query_map();
    let survey = Resource::new(
        move || params.read().get("key").unwrap_or_default(),
        get_survey,
    );
    let paging = query.with_untracked(|q| Paging::from_query(q.get_str("mode")));
    let focus = focus_mode();
    let t = texts();
    view! {
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                match survey.await {
                    Ok(survey) => view! { <SurveyForm survey paging focus/> }.into_any(),
                    Err(e) => view! { <p class="page__empty">{e.message(t)}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}

/// Posts multipart to the server fn: natively before hydration, from FormData after.
/// After hydration, answers are kept as a draft in this browser until sent.
/// Paged modes show one step (section or question) at a time; the server renders the first
/// step, so they need the client to move on.
#[component]
fn SurveyForm(survey: SurveyView, paging: Paging, focus: bool) -> impl IntoView {
    let t = texts();
    let key = StoredValue::new(survey.key.clone());
    let warn = survey.warn_double_submit;
    let action = Action::new_local(move |data: &FormData| {
        let submit = submit_survey(data.clone().into());
        async move {
            let result = submit.await;
            if result.is_ok() {
                key.with_value(|k| {
                    draft::clear(k);
                    if warn {
                        answered::remember(k);
                    }
                });
            }
            result
        }
    });
    // this browser sent answers before; known only in the browser, so shown after hydration
    let answered_before = RwSignal::new(false);
    let form = NodeRef::<html::Form>::new();
    Effect::new(move || {
        if let Some(form) = form.get() {
            answered_before.set(warn && key.with_value(|k| answered::contains(k)));
            // the page checks answers itself (`find_missing`) instead of the browser's popups
            form.set_no_validate(true);
            key.with_value(|k| draft::restore(k, &form));
        }
    });

    // Every question with the step that shows it.
    let questions = StoredValue::new(
        survey
            .sections
            .iter()
            .enumerate()
            .flat_map(|(si, s)| s.questions.iter().map(move |q| (si, q.clone())))
            .enumerate()
            .map(|(qi, (si, q))| {
                let step = match paging {
                    Paging::All => 0,
                    Paging::Sections => si,
                    Paging::Questions => qi,
                };
                (step, q)
            })
            .collect::<Vec<_>>(),
    );
    let steps = match paging {
        Paging::All => 1,
        Paging::Sections => survey.sections.len(),
        Paging::Questions => questions.with_value(Vec::len),
    }
    .max(1);
    let last = steps - 1;
    let current = RwSignal::new(0usize);

    // Questions found unanswered on submit or on leaving a step. Each is highlighted until
    // answered; the submit button stays off meanwhile.
    let missing = RwSignal::new(Vec::<String>::new());
    provide_context(Missing(missing));
    // (step, field) of every unanswered question, in survey order
    let find_missing = move |form: &HtmlFormElement| {
        let Ok(data) = FormData::new_with_form(form) else {
            return Vec::new();
        };
        questions.with_value(|qs| {
            qs.iter()
                .filter(|(_, q)| lacks_answer(q, &data))
                .map(|(step, q)| (*step, q.field()))
                .collect::<Vec<_>>()
        })
    };
    let flag = move |form: &HtmlFormElement, lacking: Vec<(usize, String)>| {
        if let Some((step, first)) = lacking.first() {
            current.set(*step);
            if let Some(el) = form
                .query_selector(&format!("[name=\"{first}\"]"))
                .ok()
                .flatten()
                .and_then(|el| el.dyn_into::<HtmlElement>().ok())
            {
                _ = el.focus();
            }
        }
        missing.set(lacking.into_iter().map(|(_, f)| f).collect());
    };
    let go = move |step: usize| {
        current.set(step);
        // the window of this page only, so an embedding page stays put
        window().scroll_to_with_x_and_y(0.0, 0.0);
    };
    let next = move || {
        let Some(form) = form.get_untracked() else {
            return;
        };
        let now = current.get_untracked();
        let lacking: Vec<_> = find_missing(&form)
            .into_iter()
            .filter(|(step, _)| *step == now)
            .collect();
        if lacking.is_empty() {
            go(now + 1);
        } else {
            flag(&form, lacking);
        }
    };

    let on_edit = move |ev: leptos::ev::Event| {
        if let Some(form) = form.get_untracked() {
            key.with_value(|k| draft::save(k, &form, &ev));
            if !missing.with_untracked(Vec::is_empty) {
                let lacking = find_missing(&form);
                missing.update(|m| m.retain(|f| lacking.iter().any(|(_, l)| l == f)));
            }
        }
    };
    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        // Enter in a field before the last step moves on
        if current.get_untracked() < last {
            next();
            return;
        }
        let Some(form) = form.get() else { return };
        let lacking = find_missing(&form);
        if !lacking.is_empty() {
            flag(&form, lacking);
            return;
        }
        let Ok(data) = FormData::new_with_form(&form) else {
            return;
        };
        action.dispatch_local(data);
    };

    let shown = move |step: usize| move || current.get() == step;
    let mut first_question = 0;
    let sections = survey
        .sections
        .into_iter()
        .enumerate()
        .map(|(i, section)| {
            let count = section.questions.len();
            let (from, to) = match paging {
                Paging::All => (0, 0),
                Paging::Sections => (i, i),
                // an empty section has no slide of its own
                Paging::Questions => (first_question, first_question + count.max(1) - 1),
            };
            let hidden = move || {
                let c = current.get();
                c < from || c > to || (paging == Paging::Questions && count == 0)
            };
            let questions = section
                .questions
                .into_iter()
                .enumerate()
                .map(|(j, question)| {
                    let step = first_question + j;
                    view! {
                        <div class="survey__step"
                            hidden=move || paging == Paging::Questions && !shown(step)()>
                            <Question question/>
                        </div>
                    }
                })
                .collect_view();
            first_question += count;
            view! {
                <section class="survey__section" hidden=hidden>
                    <div class="survey__section-head">
                        <span class="survey__number" aria-hidden="true">{i + 1}</span>
                        <div class="survey__section-intro markdown"
                            inner_html=markdown::to_html(&section.description)></div>
                    </div>
                    {questions}
                </section>
            }
        })
        .collect_view();

    let paged = paging != Paging::All;
    let color = survey.color;
    let url = <SubmitSurvey as ServerFn>::url();
    view! {
        <Title text=survey.name.clone()/>
        <form node_ref=form class="survey" class:survey--paged=paged
            class:survey--tinted=color.is_some() style=color.as_deref().map(color_style)
            method="post" action=url
            enctype="multipart/form-data" on:submit=on_submit on:input=on_edit on:change=on_edit>
            <input type="hidden" name="key" value=survey.key/>
            {focus.then(|| view! { <input type="hidden" name="focus" value="1"/> })}
            <p class="survey__repeat" role="note"
                hidden=move || !answered_before.get() || !shown(0)()>
                <svg class="survey__repeat-icon" width="20" height="20" viewBox="0 0 16 16" fill="none"
                    stroke="currentColor" stroke-width="1.75" stroke-linejoin="round" aria-hidden="true">
                    <path d="M8 1.75 14.75 14H1.25z"></path><path d="M8 6.5v3.25M8 11.75v.5"></path>
                </svg>
                {t.answered_before}
            </p>
            <header class="survey__intro card card--intro" hidden=move || !shown(0)()>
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
                <div class="survey__nav">
                    {paged.then(|| view! {
                        <button type="button" class="button button--secondary"
                            hidden=move || current.get() == 0
                            on:click=move |_| go(current.get_untracked().saturating_sub(1))>
                            {t.back}
                        </button>
                        <button type="button" class="button button--primary"
                            hidden=move || current.get() == last on:click=move |_| next()>
                            {t.next}
                        </button>
                    })}
                    <button type="submit" class="button button--primary"
                        hidden=move || current.get() != last
                        disabled=move || action.pending().get() || !missing.with(Vec::is_empty)>
                        {t.submit}
                    </button>
                    {paged.then(|| view! {
                        <span class="survey__progress" aria-live="polite">
                            {move || (t.step_of)(current.get() + 1, steps)}
                        </span>
                    })}
                </div>
                <p class="survey__note" hidden=move || current.get() != last>{t.no_passwords}</p>
            </footer>
        </form>
    }
}
