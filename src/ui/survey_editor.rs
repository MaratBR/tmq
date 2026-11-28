//! Survey editor: name, description, sections and their questions.
//! State lives in signals in the browser; Save sends the whole survey.

use crate::api::editor::{
    ConditionView, DeleteSurvey, KindDraft, QuestionDraft, SectionDraft, SurveyDraft, WhenView,
    create_survey, save_survey,
};
use crate::api::site::site_info;
use crate::i18n::Texts;
use crate::ui::auth::{CsrfField, csrf};
use crate::ui::form::FormStatus;
use crate::ui::lang_picker::texts;
use crate::ui::site::use_site;
use leptos::prelude::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Draft of a new survey: one section with one short text question.
pub fn blank_draft() -> SurveyDraft {
    SurveyDraft {
        name: String::new(),
        description: String::new(),
        color: None,
        sections: vec![blank_section()],
    }
}

fn blank_section() -> SectionDraft {
    SectionDraft {
        description: String::new(),
        questions: vec![QuestionDraft {
            kind: KindDraft::Text,
            required: false,
            text: String::new(),
            description: String::new(),
            show_if: Vec::new(),
        }],
    }
}

/// Edits one survey. `key`: the survey's link key, `None` while it is new
/// (Save then creates it). `responses` to the current revision above 0
/// shows a warning: saving starts a new revision.
#[component]
pub fn SurveyEditor(key: Option<String>, draft: SurveyDraft, responses: u64) -> impl IntoView {
    let t = texts();
    // a save starts a revision nobody has answered yet
    let answered = RwSignal::new(responses);
    let name = RwSignal::new(draft.name);
    let description = RwSignal::new(draft.description);
    let color = RwSignal::new(draft.color);
    let sections = RwSignal::new(
        draft
            .sections
            .iter()
            .map(SectionState::new)
            .collect::<Vec<_>>(),
    );
    // conditions name their source by survey-wide index; the editor keeps its id instead,
    // which stays put while questions move
    let flat = all_questions(sections);
    let ids: Vec<usize> = flat.iter().map(|q| q.id).collect();
    for (state, d) in flat
        .iter()
        .zip(draft.sections.iter().flat_map(|s| &s.questions))
    {
        let show_if = d.show_if.iter().map(|c| ConditionState::new(c, &ids));
        state.show_if.set(show_if.collect());
    }

    let save_key = key.clone();
    let save = Action::new(move |(draft, csrf): &(SurveyDraft, String)| {
        let (draft, csrf, key) = (draft.clone(), csrf.clone(), save_key.clone());
        async move {
            match key {
                Some(key) => {
                    let saved = save_survey(key, draft, csrf).await;
                    if saved.is_ok() {
                        answered.set(0);
                    }
                    saved
                }
                None => create_survey(draft, csrf).await,
            }
        }
    });
    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let sources: Sources = all_questions(sections)
            .iter()
            .enumerate()
            .map(|(i, q)| (q.id, (i, q.kind.get_untracked())))
            .collect();
        let draft = SurveyDraft {
            name: name.get_untracked(),
            description: description.get_untracked(),
            color: color.get_untracked(),
            sections: sections
                .get_untracked()
                .iter()
                .map(|s| s.draft(&sources))
                .collect(),
        };
        save.dispatch((draft, untrack(csrf)));
    };
    let add_section = move |_| {
        sections.update(|v| v.push(SectionState::new(&blank_section())));
    };

    view! {
        <form class="builder" on:submit=on_submit>
            {move || (answered.get() > 0).then(|| view! {
                <p class="builder__warning" role="note">{(t.edit_answered_warning)(answered.get())}</p>
            })}
            <div class="builder__intro card card--intro">
                <label class="field">
                    <span class="field__label">{t.survey_name}</span>
                    <input class="textbox" type="text" bind:value=name required maxlength="200"/>
                </label>
                <label class="field">
                    <span class="field__label">{t.survey_description}</span>
                    <textarea class="textbox textbox--area" rows="4" maxlength="10000"
                        bind:value=description></textarea>
                    <span class="field__hint">{t.markdown_supported}</span>
                </label>
                <ColorField color/>
            </div>
            <For each=move || sections.get() key=|s| s.id let:section>
                <SectionEditor section sections/>
            </For>
            <button type="button" class="button button--outline" on:click=add_section>
                {t.add_section}
            </button>
            <footer class="builder__footer">
                <FormStatus result=save.value() success=t.survey_saved/>
                <button type="submit" class="button button--primary"
                    disabled=move || save.pending().get()>{t.save_survey}</button>
            </footer>
        </form>
        {key.map(|key| view! { <DangerZone key/> })}
    }
}

/// Own survey color: a switch, then the picker. Shown only while the site allows
/// survey colors; otherwise the stored color is kept as it is.
#[component]
fn ColorField(color: RwSignal<Option<String>>) -> impl IntoView {
    let t = texts();
    let site = Resource::new(|| (), |_| site_info());
    // the picker remembers its value while the switch is off
    let picked = RwSignal::new(
        color
            .get_untracked()
            .unwrap_or_else(|| use_site().primary_color.get_untracked()),
    );
    let own = move || color.with(Option::is_some);
    let toggle = move |ev| {
        color.set(event_target_checked(&ev).then(|| picked.get_untracked()));
    };
    let pick = move |ev| {
        let value = event_target_value(&ev);
        picked.set(value.clone());
        color.set(Some(value));
    };
    view! {
        <Suspense fallback=|| ()>
            {move || Suspend::new(async move {
                let allowed = site.await.is_ok_and(|s| s.survey_colors);
                allowed.then(|| view! {
                    <div class="builder__row">
                        <label class="switch builder__grow">
                            <input class="switch__input" type="checkbox" role="switch"
                                prop:checked=own on:change=toggle/>
                            <span class="switch__track" aria-hidden="true"></span>
                            <span class="switch__text">
                                {t.survey_own_color}
                                <span class="field__hint">{t.survey_own_color_hint}</span>
                            </span>
                        </label>
                        <label class="field" hidden=move || !own()>
                            <span class="field__label">{t.survey_color}</span>
                            <input class="color-input" type="color"
                                prop:value=move || picked.get() on:input=pick/>
                        </label>
                    </div>
                })
            })}
        </Suspense>
    }
}

#[component]
fn SectionEditor(section: SectionState, sections: RwSignal<Vec<SectionState>>) -> impl IntoView {
    let t = texts();
    let id = section.id;
    // read outside `update`: the signal is locked while it runs
    let pos = move || sections.with(|v| v.iter().position(|s| s.id == id).unwrap_or(0));
    let count = move || sections.with(Vec::len);
    let questions = section.questions;
    let add_question = move |_| {
        questions.update(|v| v.push(QuestionState::new(&blank_section().questions[0])));
    };
    let heading_id = format!("section-{id}");
    let labelled_by = heading_id.clone();

    view! {
        <section class="builder__section" aria-labelledby=labelled_by>
            <div class="builder__section-head">
                <span class="builder__number" aria-hidden="true">{move || pos() + 1}</span>
                <h2 id=heading_id class="builder__heading">{move || (t.section_n)(pos() + 1)}</h2>
                <Tools
                    up=Callback::new(move |_| { let i = pos(); sections.update(|v| swap(v, i, i.wrapping_sub(1))) })
                    down=Callback::new(move |_| { let i = pos(); sections.update(|v| swap(v, i, i + 1)) })
                    remove=Callback::new(move |_| { let i = pos(); sections.update(|v| { v.remove(i); }) })
                    first=Signal::derive(move || pos() == 0)
                    last=Signal::derive(move || pos() + 1 == count())
                    only=Signal::derive(move || count() == 1)
                    remove_label=t.remove_section/>
            </div>
            <label class="field">
                <span class="field__label">{t.section_intro}</span>
                <textarea class="textbox textbox--area" rows="2" maxlength="10000"
                    bind:value=section.description></textarea>
                <span class="field__hint">{t.markdown_supported}</span>
            </label>
            <For each=move || questions.get() key=|q| q.id let:question>
                <QuestionEditor question questions sections/>
            </For>
            <button type="button" class="button button--outline builder__add" on:click=add_question>
                {t.add_question}
            </button>
        </section>
    }
    .into_any()
}

#[component]
fn QuestionEditor(
    question: QuestionState,
    questions: RwSignal<Vec<QuestionState>>,
    sections: RwSignal<Vec<SectionState>>,
) -> impl IntoView {
    let t = texts();
    let id = question.id;
    let pos = move || questions.with(|v| v.iter().position(|q| q.id == id).unwrap_or(0));
    let count = move || questions.with(Vec::len);
    // numbered across sections, as in error messages
    let number = move || {
        sections.with(|all| {
            let mut n = 0;
            for s in all {
                let found = s.questions.with(|qs| {
                    qs.iter()
                        .position(|q| q.id == id)
                        .map(|i| n + i + 1)
                        .ok_or(qs.len())
                });
                match found {
                    Ok(n) => return n,
                    Err(len) => n += len,
                }
            }
            n
        })
    };
    let QuestionState { kind, .. } = question;
    let heading_id = format!("question-{id}");
    let labelled_by = heading_id.clone();
    let kinds = Kind::ALL.map(|k| {
        view! { <option value=k.code() selected=move || kind.get() == k>{k.label(t)}</option> }
    });

    view! {
        <fieldset class="builder__question card" aria-labelledby=labelled_by>
            <div class="builder__question-head">
                <h3 id=heading_id class="builder__subheading">{move || (t.question_n)(number())}</h3>
                <Tools
                    up=Callback::new(move |_| { let i = pos(); questions.update(|v| swap(v, i, i.wrapping_sub(1))) })
                    down=Callback::new(move |_| { let i = pos(); questions.update(|v| swap(v, i, i + 1)) })
                    remove=Callback::new(move |_| { let i = pos(); questions.update(|v| { v.remove(i); }) })
                    first=Signal::derive(move || pos() == 0)
                    last=Signal::derive(move || pos() + 1 == count())
                    only=Signal::derive(|| false)
                    remove_label=t.remove_question/>
            </div>
            <label class="field">
                <span class="field__label">{t.question_text}</span>
                <input class="textbox" type="text" bind:value=question.text required maxlength="500"/>
            </label>
            <label class="field">
                <span class="field__label">{t.question_details}</span>
                <textarea class="textbox textbox--area" rows="2" maxlength="10000"
                    bind:value=question.description></textarea>
                <span class="field__hint">{t.markdown_supported}</span>
            </label>
            <div class="builder__row">
                <label class="field builder__grow">
                    <span class="field__label">{t.question_kind}</span>
                    <select class="textbox textbox--select"
                        on:change=move |ev| kind.set(Kind::parse(&event_target_value(&ev)))>
                        {kinds}
                    </select>
                </label>
                <label class="switch builder__required">
                    <input class="switch__input" type="checkbox" role="switch" bind:checked=question.required/>
                    <span class="switch__track" aria-hidden="true"></span>
                    {t.required}
                </label>
            </div>
            {move || match kind.get() {
                Kind::Choice => Some(view! { <ChoiceFields question/> }.into_any()),
                Kind::Number => Some(view! { <NumberFields question/> }.into_any()),
                _ => None,
            }}
            <ShowIfFields question sections/>
        </fieldset>
    }
    // erased: the nested editors' view type overflows the compiler's depth limit
    .into_any()
}

/// An earlier question a condition can depend on.
#[derive(Clone, Copy)]
struct Source {
    question: QuestionState,
    /// Numbered across sections, from 1.
    n: usize,
}

/// Choice, switch and number questions before `id`, in survey order.
fn sources_before(sections: RwSignal<Vec<SectionState>>, id: usize) -> Vec<Source> {
    let mut out = Vec::new();
    let mut n = 0;
    sections.with(|all| {
        for s in all {
            let done = s.questions.with(|qs| {
                for q in qs {
                    if q.id == id {
                        return true;
                    }
                    n += 1;
                    if matches!(q.kind.get(), Kind::Choice | Kind::Bool | Kind::Number) {
                        out.push(Source { question: *q, n });
                    }
                }
                false
            });
            if done {
                break;
            }
        }
    });
    out
}

/// "Show only if": conditions on earlier answers, all of which must match.
#[component]
fn ShowIfFields(question: QuestionState, sections: RwSignal<Vec<SectionState>>) -> impl IntoView {
    let t = texts();
    let id = question.id;
    let conditions = question.show_if;
    let sources = Signal::derive(move || sources_before(sections, id));
    let add = move |_| conditions.update(|v| v.push(ConditionState::blank()));
    // nothing to depend on yet: the first question, or only text and files before it
    let unused = move || sources.with(Vec::is_empty) && conditions.with(Vec::is_empty);
    view! {
        <div class="builder__conditions" hidden=unused>
            <span class="field__label">{t.show_if}</span>
            <span class="field__hint">{t.show_if_hint}</span>
            <For each=move || conditions.get() key=|c| c.id let:condition>
                <ConditionEditor condition conditions sources/>
            </For>
            <button type="button" class="button button--outline builder__add"
                hidden=move || sources.with(Vec::is_empty) on:click=add>
                {t.add_condition}
            </button>
        </div>
    }
}

#[component]
fn ConditionEditor(
    condition: ConditionState,
    conditions: RwSignal<Vec<ConditionState>>,
    sources: Signal<Vec<Source>>,
) -> impl IntoView {
    let t = texts();
    let ConditionState { id, source, .. } = condition;
    let chosen = move || {
        let wanted = source.get()?;
        sources.with(|all| all.iter().copied().find(|s| s.question.id == wanted))
    };
    let options = move || {
        sources
            .get()
            .into_iter()
            .map(|s| {
                let qid = s.question.id;
                let text = move || (t.question_n_text)(s.n, &s.question.text.get());
                view! { <option value=qid.to_string() selected=move || source.get() == Some(qid)>{text}</option> }
            })
            .collect_view()
    };
    let remove = move |_| conditions.update(|v| v.retain(|c| c.id != id));
    let fields = move || {
        let s = chosen()?;
        Some(match s.question.kind.get() {
            Kind::Choice => view! { <PickedFields condition source=s.question/> }.into_any(),
            Kind::Bool => view! {
                <label class="field builder__small">
                    <span class="field__label">{t.switch_state}</span>
                    <select class="textbox textbox--select"
                        on:change=move |ev| condition.on.set(event_target_value(&ev) == "on")>
                        <option value="on" selected=move || condition.on.get()>{t.switched_on}</option>
                        <option value="off" selected=move || !condition.on.get()>{t.switched_off}</option>
                    </select>
                </label>
            }
            .into_any(),
            _ => view! {
                <div class="builder__row">
                    <label class="field builder__small">
                        <span class="field__label">{t.minimum}</span>
                        <input class="textbox" type="text" inputmode="decimal" bind:value=condition.min/>
                    </label>
                    <label class="field builder__small">
                        <span class="field__label">{t.maximum}</span>
                        <input class="textbox" type="text" inputmode="decimal" bind:value=condition.max/>
                    </label>
                </div>
                <span class="field__hint">{t.show_if_range_hint}</span>
            }
            .into_any(),
        })
    };
    view! {
        <div class="builder__condition">
            <div class="builder__row">
                <label class="field builder__grow">
                    <span class="field__label">{t.show_if_source}</span>
                    <select class="textbox textbox--select"
                        on:change=move |ev| source.set(event_target_value(&ev).parse().ok())>
                        <option value="" selected=move || chosen().is_none()>{t.pick_question}</option>
                        {options}
                    </select>
                </label>
                <button type="button" class="icon-button icon-button--danger builder__remove"
                    aria-label=t.remove_condition title=t.remove_condition on:click=remove>
                    <svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor"
                        stroke-width="2" stroke-linecap="round" aria-hidden="true">
                        <path d="M4.5 4.5l9 9M13.5 4.5l-9 9"></path>
                    </svg>
                </button>
            </div>
            {fields}
        </div>
    }
    .into_any()
}

/// A tile per option of a choice `source`; the condition matches if any picked one is.
#[component]
fn PickedFields(condition: ConditionState, source: QuestionState) -> impl IntoView {
    let t = texts();
    let picked = condition.picked;
    let tiles = move || {
        source
            .options
            .get()
            .lines()
            .map(str::trim)
            .filter(|o| !o.is_empty())
            .map(str::to_owned)
            .enumerate()
            .map(|(i, label)| {
                let bit = 1u64.checked_shl(i as u32).unwrap_or(0);
                view! {
                    <label class="choice">
                        <input class="choice__input" type="checkbox"
                            prop:checked=move || picked.get() & bit != 0
                            on:change=move |ev| picked.update(|p| {
                                if event_target_checked(&ev) { *p |= bit } else { *p &= !bit }
                            })/>
                        <span class="choice__mark" aria-hidden="true"></span>
                        <span class="choice__label">{label}</span>
                    </label>
                }
            })
            .collect_view()
    };
    view! {
        <div class="field">
            <span class="field__label">{t.show_if_any_of}</span>
            <div class="builder__choices">{tiles}</div>
        </div>
    }
}

#[component]
fn ChoiceFields(question: QuestionState) -> impl IntoView {
    let t = texts();
    view! {
        <label class="field">
            <span class="field__label">{t.options_one_per_line}</span>
            <textarea class="textbox textbox--area" rows="4" bind:value=question.options></textarea>
        </label>
        <div class="builder__row">
            <label class="field builder__small">
                <span class="field__label">{t.fewest_picks}</span>
                <input class="textbox" type="number" min="1" max="63" inputmode="numeric"
                    bind:value=question.fewest/>
            </label>
            <label class="field builder__small">
                <span class="field__label">{t.most_picks}</span>
                <input class="textbox" type="number" min="1" max="63" inputmode="numeric"
                    bind:value=question.most/>
            </label>
        </div>
    }
}

#[component]
fn NumberFields(question: QuestionState) -> impl IntoView {
    let t = texts();
    view! {
        <div class="builder__row">
            <label class="field builder__small">
                <span class="field__label">{t.decimal_places}</span>
                <input class="textbox" type="number" min="0" max="6" inputmode="numeric"
                    bind:value=question.decimals/>
            </label>
            <label class="field builder__small">
                <span class="field__label">{t.minimum}</span>
                <input class="textbox" type="text" inputmode="decimal" bind:value=question.min/>
            </label>
            <label class="field builder__small">
                <span class="field__label">{t.maximum}</span>
                <input class="textbox" type="text" inputmode="decimal" bind:value=question.max/>
            </label>
        </div>
        <span class="field__hint">{t.no_limit_hint}</span>
    }
}

/// Move up, move down and remove buttons for one item of a list.
#[component]
fn Tools(
    up: Callback<()>,
    down: Callback<()>,
    remove: Callback<()>,
    #[prop(into)] first: Signal<bool>,
    #[prop(into)] last: Signal<bool>,
    /// The list's only item: can't be removed.
    #[prop(into)]
    only: Signal<bool>,
    remove_label: &'static str,
) -> impl IntoView {
    let t = texts();
    let icon = |path: &'static str| {
        view! {
            <svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor"
                stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d=path></path>
            </svg>
        }
    };
    view! {
        <div class="builder__tools">
            <button type="button" class="icon-button" aria-label=t.move_up title=t.move_up
                disabled=first on:click=move |_| up.run(())>{icon("M9 14V4M4.5 8.5 9 4l4.5 4.5")}</button>
            <button type="button" class="icon-button" aria-label=t.move_down title=t.move_down
                disabled=last on:click=move |_| down.run(())>{icon("M9 4v10M4.5 9.5 9 14l4.5-4.5")}</button>
            <button type="button" class="icon-button icon-button--danger" aria-label=remove_label
                title=remove_label disabled=only on:click=move |_| remove.run(())>
                {icon("M4.5 4.5l9 9M13.5 4.5l-9 9")}
            </button>
        </div>
    }
}

/// Delete with a confirm step.
#[component]
fn DangerZone(key: String) -> impl IntoView {
    let t = texts();
    let delete = ServerAction::<DeleteSurvey>::new();
    let confirming = RwSignal::new(false);
    let key = StoredValue::new(key);
    view! {
        <section class="builder__danger card">
            <h2 class="builder__heading">{t.delete_survey}</h2>
            <p class="builder__text">{t.delete_survey_warning}</p>
            <Show
                when=move || confirming.get()
                fallback=move || view! {
                    <button type="button" class="button button--outline"
                        on:click=move |_| confirming.set(true)>{t.delete_survey}</button>
                }
            >
                <ActionForm action=delete attr:class="form">
                    <input type="hidden" name="key" value=key.get_value()/>
                    <CsrfField/>
                    <FormStatus result=delete.value()/>
                    <div class="builder__row">
                        <button type="submit" class="button button--danger"
                            disabled=move || delete.pending().get()>{t.delete_for_good}</button>
                        <button type="button" class="button button--outline"
                            on:click=move |_| confirming.set(false)>{t.cancel}</button>
                    </div>
                </ActionForm>
            </Show>
        </section>
    }
}

/// Swap two items if both exist.
fn swap<T>(v: &mut [T], a: usize, b: usize) {
    if a < v.len() && b < v.len() {
        v.swap(a, b);
    }
}

/// Keys for `For`: unique within the page.
fn next_id() -> usize {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy)]
struct SectionState {
    id: usize,
    description: RwSignal<String>,
    questions: RwSignal<Vec<QuestionState>>,
}

impl SectionState {
    fn new(d: &SectionDraft) -> Self {
        Self {
            id: next_id(),
            description: RwSignal::new(d.description.clone()),
            questions: RwSignal::new(d.questions.iter().map(QuestionState::new).collect()),
        }
    }

    fn draft(&self, sources: &Sources) -> SectionDraft {
        SectionDraft {
            description: self.description.get_untracked(),
            questions: self
                .questions
                .get_untracked()
                .iter()
                .map(|q| q.draft(sources))
                .collect(),
        }
    }
}

/// Every question, in survey order.
fn all_questions(sections: RwSignal<Vec<SectionState>>) -> Vec<QuestionState> {
    sections.with_untracked(|all| {
        all.iter()
            .flat_map(|s| s.questions.get_untracked())
            .collect()
    })
}

/// Editor question id → survey-wide index and kind, at save time.
type Sources = HashMap<usize, (usize, Kind)>;

/// One condition of a question. Settings for every source kind are kept, as in
/// `QuestionState`; only the source's are sent.
#[derive(Clone, Copy)]
struct ConditionState {
    id: usize,
    /// Editor id of the source question; `None` until picked.
    source: RwSignal<Option<usize>>,
    /// Choice: options that match.
    picked: RwSignal<u64>,
    /// Switch: the state that matches.
    on: RwSignal<bool>,
    /// Number: bounds as typed.
    min: RwSignal<String>,
    max: RwSignal<String>,
}

impl ConditionState {
    fn blank() -> Self {
        Self {
            id: next_id(),
            source: RwSignal::new(None),
            picked: RwSignal::new(0),
            on: RwSignal::new(true),
            min: RwSignal::new(String::new()),
            max: RwSignal::new(String::new()),
        }
    }

    /// `ids`: editor ids of all questions, in survey order.
    fn new(c: &ConditionView, ids: &[usize]) -> Self {
        let s = Self::blank();
        s.source.set(ids.get(c.source).copied());
        match &c.when {
            WhenView::Picked(mask) => s.picked.set(*mask),
            WhenView::Switch(on) => s.on.set(*on),
            WhenView::Range { min, max } => {
                s.min.set(min.clone());
                s.max.set(max.clone());
            }
        }
        s
    }

    /// `None` while no source is picked, or once it is removed.
    fn draft(&self, sources: &Sources) -> Option<ConditionView> {
        let &(source, kind) = sources.get(&self.source.get_untracked()?)?;
        let when = match kind {
            Kind::Choice => WhenView::Picked(self.picked.get_untracked()),
            Kind::Number => WhenView::Range {
                min: self.min.get_untracked(),
                max: self.max.get_untracked(),
            },
            // a switch; or a source changed to a kind conditions can't use, which the
            // server then refuses with its reason
            _ => WhenView::Switch(self.on.get_untracked()),
        };
        Some(ConditionView { source, when })
    }
}

/// One question. Settings of every kind are kept, so switching kinds
/// back and forth loses nothing; only the picked kind's are sent.
/// Numbers stay text while typed.
#[derive(Clone, Copy)]
struct QuestionState {
    id: usize,
    kind: RwSignal<Kind>,
    required: RwSignal<bool>,
    text: RwSignal<String>,
    description: RwSignal<String>,
    /// Choice: one option per line, fewest and most picks.
    options: RwSignal<String>,
    fewest: RwSignal<String>,
    most: RwSignal<String>,
    /// Number: fraction digits, bounds.
    decimals: RwSignal<String>,
    min: RwSignal<String>,
    max: RwSignal<String>,
    /// Set by the editor once every question has an id.
    show_if: RwSignal<Vec<ConditionState>>,
}

impl QuestionState {
    fn new(d: &QuestionDraft) -> Self {
        let (mut options, mut fewest, mut most) = (String::new(), 1, 1);
        let (mut decimals, mut min, mut max) = (0, String::new(), String::new());
        let kind = match &d.kind {
            KindDraft::Text => Kind::Text,
            KindDraft::RichText => Kind::RichText,
            KindDraft::Bool => Kind::Bool,
            KindDraft::File => Kind::File,
            KindDraft::Choice {
                options: o,
                min: a,
                max: b,
            } => {
                (options, fewest, most) = (o.join("\n"), *a, *b);
                Kind::Choice
            }
            KindDraft::Number {
                decimals: d,
                min: a,
                max: b,
            } => {
                (decimals, min, max) = (*d, a.clone(), b.clone());
                Kind::Number
            }
        };
        Self {
            id: next_id(),
            kind: RwSignal::new(kind),
            required: RwSignal::new(d.required),
            text: RwSignal::new(d.text.clone()),
            description: RwSignal::new(d.description.clone()),
            options: RwSignal::new(options),
            fewest: RwSignal::new(fewest.to_string()),
            most: RwSignal::new(most.to_string()),
            decimals: RwSignal::new(decimals.to_string()),
            min: RwSignal::new(min),
            max: RwSignal::new(max),
            show_if: RwSignal::new(Vec::new()),
        }
    }

    fn draft(&self, sources: &Sources) -> QuestionDraft {
        // empty = 0; junk or too large = past every limit, so the server says why
        let small = |s: RwSignal<String>| {
            let s = s.get_untracked();
            match s.trim() {
                "" => 0,
                s => s.parse().unwrap_or(u8::MAX),
            }
        };
        let kind = match self.kind.get_untracked() {
            Kind::Text => KindDraft::Text,
            Kind::RichText => KindDraft::RichText,
            Kind::Bool => KindDraft::Bool,
            Kind::File => KindDraft::File,
            Kind::Choice => KindDraft::Choice {
                options: self
                    .options
                    .get_untracked()
                    .lines()
                    .map(str::trim)
                    .filter(|o| !o.is_empty())
                    .map(str::to_owned)
                    .collect(),
                min: small(self.fewest),
                max: small(self.most),
            },
            Kind::Number => KindDraft::Number {
                decimals: small(self.decimals),
                min: self.min.get_untracked(),
                max: self.max.get_untracked(),
            },
        };
        QuestionDraft {
            kind,
            required: self.required.get_untracked(),
            text: self.text.get_untracked(),
            description: self.description.get_untracked(),
            show_if: self
                .show_if
                .get_untracked()
                .iter()
                .filter_map(|c| c.draft(sources))
                .collect(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Text,
    RichText,
    Number,
    Choice,
    Bool,
    File,
}

impl Kind {
    const ALL: [Self; 6] = [
        Self::Text,
        Self::RichText,
        Self::Choice,
        Self::Number,
        Self::Bool,
        Self::File,
    ];

    /// `<option>` value.
    fn code(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::RichText => "rich-text",
            Self::Number => "number",
            Self::Choice => "choice",
            Self::Bool => "switch",
            Self::File => "file",
        }
    }

    fn parse(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|k| k.code() == code)
            .unwrap_or(Self::Text)
    }

    fn label(self, t: &Texts) -> &'static str {
        match self {
            Self::Text => t.kind_text,
            Self::RichText => t.kind_rich_text,
            Self::Number => t.kind_number,
            Self::Choice => t.kind_choice,
            Self::Bool => t.kind_bool,
            Self::File => t.kind_file,
        }
    }
}
