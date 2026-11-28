//! One survey question as a form control. Answers go out as plain form fields
//! named by `QuestionView::field`, so the form also submits before hydration.
//! Values set from code fire the usual event (`draft::notify`), so the draft sees them.

use crate::api::survey::{KindView, QuestionView, WhenView};
use crate::ui::draft::notify;
use crate::ui::lang_picker::texts;
use crate::ui::markdown;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{File, FormData};

/// Fields of the questions still lacking an answer, as found by the survey form on submit.
/// Those questions are highlighted until answered.
#[derive(Clone, Copy)]
pub struct Missing(pub RwSignal<Vec<String>>);

/// Whether `question` lacks an answer in `data`: required and empty, or fewer picks than
/// a choice asks for. Formats and bounds are left to the server.
pub fn lacks_answer(question: &QuestionView, data: &FormData) -> bool {
    let given = data
        .get_all(&question.field())
        .iter()
        .filter(|v| match v.as_string() {
            Some(s) => !s.trim().is_empty(),
            // an empty file input sends a nameless file
            None => v.dyn_ref::<File>().is_some_and(|f| !f.name().is_empty()),
        })
        .count();
    match &question.kind {
        KindView::Choice { min, .. } => {
            let min = usize::from(*min);
            (question.required && given < min.max(1)) || (given > 0 && given < min)
        }
        // a required switch must be on
        _ => question.required && given == 0,
    }
}

/// Which of `questions` (the whole survey, in order) show, given each field's text values
/// (`values(field)`; none for a fresh form). The server's rule: a question shows while all
/// its conditions match, and a hidden or unanswered source never matches. Numbers compare
/// as `f64`; the server decides exactly.
pub fn shown(questions: &[&QuestionView], values: impl Fn(&str) -> Vec<String>) -> Vec<bool> {
    let mut shown = Vec::with_capacity(questions.len());
    for q in questions {
        let on = q.show_if.iter().all(|c| {
            shown.get(c.source).copied().unwrap_or(false)
                && questions
                    .get(c.source)
                    .is_some_and(|source| matches(&c.when, &values(&source.field())))
        });
        shown.push(on);
    }
    shown
}

/// Text values of each field in `data`, for `shown`.
pub fn form_values(data: &FormData) -> impl Fn(&str) -> Vec<String> {
    |field| {
        data.get_all(field)
            .iter()
            .filter_map(|v| v.as_string())
            .collect()
    }
}

/// `values`: the fields of a source that shows, so they are its answer.
fn matches(when: &WhenView, values: &[String]) -> bool {
    match when {
        // values are option indexes
        WhenView::Picked(mask) => values.iter().any(|v| {
            v.parse::<u32>()
                .ok()
                .and_then(|i| 1u64.checked_shl(i))
                .is_some_and(|bit| mask & bit != 0)
        }),
        // an absent field is a switch left off
        WhenView::Switch(on) => !values.is_empty() == *on,
        WhenView::Range { min, max } => {
            let number = |s: &str| s.trim().parse::<f64>().ok();
            let Some(value) = values.first().and_then(|v| number(v)) else {
                return false;
            };
            number(min).is_none_or(|min| value >= min) && number(max).is_none_or(|max| value <= max)
        }
    }
}

#[component]
pub fn Question(question: QuestionView) -> impl IntoView {
    let t = texts();
    let field = question.field();
    // a switch is always answered: off unless switched on
    let optional = !question.required && question.kind != KindView::Bool;
    let desc_id = (!question.description.is_empty()).then(|| format!("{field}-desc"));
    let description = desc_id.clone().map(|id| {
        view! {
            <div id=id class="question__description markdown"
                inner_html=markdown::to_html(&question.description)></div>
        }
    });
    let label = view! {
        {question.text}
        {optional.then(|| view! { " " <span class="question__optional">{t.optional}</span> })}
    };
    let required = question.required;
    let missing = use_context::<Missing>();
    let is_missing = Signal::derive({
        let field = field.clone();
        move || missing.is_some_and(|m| m.0.with(|f| f.contains(&field)))
    });
    let missing_note = move || {
        view! { <p class="question__missing" hidden=move || !is_missing.get()>{t.question_missing}</p> }
    };

    match question.kind {
        KindView::Choice { options, min, max } => view! {
            <fieldset class="question card" class:question--missing=is_missing
                aria-describedby=desc_id>
                <legend class="question__label">{label}</legend>
                {description}
                <Choices field options min max required/>
                {missing_note()}
            </fieldset>
        }
        .into_any(),
        kind => {
            let control = match kind {
                KindView::Text => view! {
                    <input id=field.clone() name=field.clone() class="textbox" type="text"
                        placeholder=t.your_answer maxlength="10000"
                        required=required aria-describedby=desc_id/>
                }
                .into_any(),
                KindView::RichText => view! { <RichText field=field.clone() desc_id/> }.into_any(),
                KindView::Number { decimals, min, max } => view! {
                    <Stepper field=field.clone() desc_id required decimals min max/>
                }
                .into_any(),
                KindView::Bool => {
                    view! { <Switch field=field.clone() desc_id required/> }.into_any()
                }
                KindView::File { max_size } => view! {
                    <FilePicker field=field.clone() desc_id required max_size/>
                }
                .into_any(),
                KindView::Choice { .. } => unreachable!("handled above"),
            };
            view! {
                <div class="question card" class:question--missing=is_missing>
                    <label class="question__label" for=field>{label}</label>
                    {description}
                    {control}
                    {missing_note()}
                </div>
            }
            .into_any()
        }
    }
}

/// Radio tiles for one pick, else checkbox tiles that stop at `max`.
#[component]
fn Choices(field: String, options: Vec<String>, min: u8, max: u8, required: bool) -> impl IntoView {
    let t = texts();
    let single = min == 1 && max == 1;
    let picked = RwSignal::new(0u64);
    let count = move || picked.get().count_ones();
    let hint = (!single).then(|| {
        let rule = if min == max {
            (t.choose_exactly)(min)
        } else {
            (t.choose_range)(min, max)
        };
        view! {
            <div class="question__meta">
                <span>{rule}</span>
                <span class="question__count" aria-live="polite">{count} "/" {max}</span>
            </div>
        }
    });
    let tiles = options
        .into_iter()
        .enumerate()
        .map(|(i, label)| {
            let bit = 1u64 << i;
            let full = move || !single && picked.get() & bit == 0 && count() >= u32::from(max);
            view! {
                <label class="choice">
                    <input class="choice__input" type=if single { "radio" } else { "checkbox" }
                        name=field.clone() value=i.to_string() required=single && required
                        prop:disabled=full
                        on:change=move |ev| picked.update(|p| {
                            if event_target_checked(&ev) { *p |= bit } else { *p &= !bit }
                        })/>
                    <span class="choice__mark" class:choice__mark--round=single aria-hidden="true"></span>
                    <span class="choice__label">{label}</span>
                </label>
            }
        })
        .collect_view();
    view! {
        {hint}
        <div class="question__choices">{tiles}</div>
    }
}

/// Number box with step buttons. Steps by 1, kept inside the bounds.
#[component]
fn Stepper(
    field: String,
    desc_id: Option<String>,
    required: bool,
    decimals: u8,
    min: Option<String>,
    max: Option<String>,
) -> impl IntoView {
    let t = texts();
    let input = NodeRef::<html::Input>::new();
    let lo = min.as_deref().and_then(|s| s.parse::<f64>().ok());
    let hi = max.as_deref().and_then(|s| s.parse::<f64>().ok());
    let step = move |delta: f64| {
        let Some(el) = input.get() else { return };
        let mut next = match el.value().trim().parse::<f64>() {
            Ok(v) => v + delta,
            // empty counts as 0
            Err(_) => delta,
        };
        if let Some(lo) = lo {
            next = next.max(lo);
        }
        if let Some(hi) = hi {
            next = next.min(hi);
        }
        el.set_value(&format!("{next:.*}", usize::from(decimals)));
        notify(&el, "input");
    };

    let (min, max) = (min.as_deref().map(plain), max.as_deref().map(plain));
    let hint = (t.number_hint)(decimals, min.as_deref(), max.as_deref());
    let hint_id = format!("{field}-hint");
    let described = desc_id.map_or(hint_id.clone(), |d| format!("{d} {hint_id}"));
    let negative = lo.is_none_or(|lo| lo < 0.0);
    let mode = match (negative, decimals) {
        // phone number pads have no minus key
        (true, _) => "text",
        (false, 0) => "numeric",
        (false, _) => "decimal",
    };

    view! {
        <div class="question__row">
            <div class="stepper">
                <button type="button" class="stepper__button" aria-label=t.decrease
                    on:click=move |_| step(-1.0)>
                    <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor"
                        stroke-width="2" aria-hidden="true"><path d="M3 8h10"></path></svg>
                </button>
                <input node_ref=input id=field.clone() name=field class="stepper__input" type="text"
                    inputmode=mode autocomplete="off" placeholder="0" required=required
                    aria-describedby=described on:input=move |_| keep_numeric(input, negative, decimals)/>
                <button type="button" class="stepper__button" aria-label=t.increase
                    on:click=move |_| step(1.0)>
                    <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor"
                        stroke-width="2" aria-hidden="true"><path d="M3 8h10M8 3v10"></path></svg>
                </button>
            </div>
            <span id=hint_id class="question__hint">{hint}</span>
        </div>
    }
}

/// Drops typed or pasted characters that can't be part of the number, keeping the caret
/// in place. Fires `input` again when it changes the value, so the draft sees the result.
fn keep_numeric(input: NodeRef<html::Input>, negative: bool, decimals: u8) {
    let Some(el) = input.get() else { return };
    let value = el.value();
    let kept = numeric(&value, negative, decimals);
    if kept == value {
        return;
    }
    // the dom counts in utf-16 units; every kept character is ascii
    let caret = el.selection_start().ok().flatten().unwrap_or(u32::MAX) as usize;
    let mut units = 0;
    let before: String = value
        .chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= caret
        })
        .collect();
    let caret = numeric(&before, negative, decimals).len() as u32;
    el.set_value(&kept);
    _ = el.set_selection_range(caret, caret);
    notify(&el, "input");
}

/// Plain decimal characters of `s`: digits, one leading minus if `negative`, one point
/// if `decimals > 0`. No exponents or group separators.
fn numeric(s: &str, negative: bool, decimals: u8) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let keep = match c {
            '0'..='9' => true,
            '-' => negative && out.is_empty(),
            '.' => decimals > 0 && !out.contains('.'),
            _ => false,
        };
        if keep {
            out.push(c);
        }
    }
    out
}

/// Decimal text without trailing fraction zeros: "40.0" -> "40".
fn plain(s: &str) -> String {
    match s.contains('.') {
        true => s.trim_end_matches('0').trim_end_matches('.').to_owned(),
        false => s.to_owned(),
    }
}

/// Checkbox shown as an on/off switch. Css draws the state.
#[component]
fn Switch(field: String, desc_id: Option<String>, required: bool) -> impl IntoView {
    let t = texts();
    view! {
        <label class="switch">
            <input id=field.clone() name=field class="switch__input" type="checkbox" role="switch"
                required=required aria-describedby=desc_id/>
            <span class="switch__track" aria-hidden="true"></span>
            <span class="switch__state switch__state--off" aria-hidden="true">{t.no}</span>
            <span class="switch__state switch__state--on" aria-hidden="true">{t.yes}</span>
        </label>
    }
}

/// Markdown answer: write with a small toolbar, or preview.
#[component]
fn RichText(field: String, desc_id: Option<String>) -> impl IntoView {
    let t = texts();
    let area = NodeRef::<html::Textarea>::new();
    let text = RwSignal::new(String::new());
    let preview = RwSignal::new(false);
    let tool = move |label: &'static str, path: &'static str, edit: Edit| {
        view! {
            <button type="button" class="editor__tool" aria-label=label
                on:click=move |_| if let Some(el) = area.get() { apply(&el, edit) }>
                <svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor"
                    stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d=path></path>
                </svg>
            </button>
        }
    };

    view! {
        <div class="editor">
            <div class="editor__bar">
                <div class="editor__tabs" role="tablist" aria-label=t.editor_mode>
                    <button type="button" role="tab" class="editor__tab"
                        aria-selected=move || (!preview.get()).to_string()
                        on:click=move |_| preview.set(false)>{t.write}</button>
                    <button type="button" role="tab" class="editor__tab"
                        aria-selected=move || preview.get().to_string()
                        on:click=move |_| preview.set(true)>{t.preview}</button>
                </div>
                <div class="editor__tools" hidden=preview>
                    {tool(t.bold, "M5 3.5h5a3 3 0 010 6H5zM5 9.5h5.8a3 3 0 010 6H5z", Edit::Wrap("**"))}
                    {tool(t.italic, "M8 3.5h6M4 14.5h6M11 3.5l-4 11", Edit::Wrap("_"))}
                    {tool(t.link, "M7.5 10.5a3 3 0 004.2 0l2.6-2.6a3 3 0 00-4.2-4.2l-.9.9M10.5 7.5a3 3 0 00-4.2 0L3.7 10.1a3 3 0 004.2 4.2l.9-.9", Edit::Link)}
                    {tool(t.bulleted_list, "M7 4.5h8M7 9h8M7 13.5h8M3 4.5h.5M3 9h.5M3 13.5h.5", Edit::List)}
                    {tool(t.code, "M6 5L2.5 9 6 13M12 5l3.5 4-3.5 4", Edit::Wrap("`"))}
                </div>
            </div>
            <textarea node_ref=area id=field.clone() name=field class="editor__input" rows="6"
                maxlength="10000" placeholder=t.write_answer aria-describedby=desc_id
                hidden=preview on:input=move |ev| text.set(event_target_value(&ev))></textarea>
            <div class="editor__preview markdown" hidden=move || !preview.get()
                inner_html=move || if preview.get() { markdown::to_html(&text.get()) } else { String::new() }>
            </div>
            <div class="editor__foot">{t.markdown_supported}</div>
        </div>
    }
}

#[derive(Clone, Copy)]
enum Edit {
    /// Put the marker on both sides of the selection.
    Wrap(&'static str),
    /// `[selection](url)`, selecting `url`.
    Link,
    /// Start each selected line with `- `.
    List,
}

fn apply(el: &leptos::web_sys::HtmlTextAreaElement, edit: Edit) {
    let value = el.value();
    // the dom counts in utf-16 units
    let byte = |units: u32| {
        let mut n = 0;
        value
            .char_indices()
            .find(|(_, c)| {
                let done = n >= units;
                n += c.len_utf16() as u32;
                done
            })
            .map_or(value.len(), |(i, _)| i)
    };
    let start = byte(el.selection_start().ok().flatten().unwrap_or(0));
    let end = byte(el.selection_end().ok().flatten().unwrap_or(0)).max(start);
    let (head, sel, tail) = (&value[..start], &value[start..end], &value[end..]);

    let (middle, select) = match edit {
        Edit::Wrap(m) => (format!("{m}{sel}{m}"), m.len()..m.len() + sel.len()),
        Edit::Link => {
            let label = if sel.is_empty() { "text" } else { sel };
            let at = label.len() + 3;
            (format!("[{label}](url)"), at..at + 3)
        }
        Edit::List => {
            let line_start = head.rfind('\n').map_or(0, |i| i + 1);
            let lines = &value[line_start..end];
            let listed = lines
                .split('\n')
                .map(|l| format!("- {l}"))
                .collect::<Vec<_>>()
                .join("\n");
            let new = format!("{}{listed}{tail}", &value[..line_start]);
            let caret = utf16_len(&new[..line_start + listed.len()]);
            return finish(el, new, caret..caret);
        }
    };
    let new = format!("{head}{middle}{tail}");
    let base = utf16_len(head);
    let range = base + utf16_len(&middle[..select.start])..base + utf16_len(&middle[..select.end]);
    finish(el, new, range);
}

fn utf16_len(s: &str) -> u32 {
    s.encode_utf16().count() as u32
}

fn finish(el: &leptos::web_sys::HtmlTextAreaElement, new: String, select: std::ops::Range<u32>) {
    el.set_value(&new);
    _ = el.set_selection_range(select.start, select.end);
    _ = el.focus();
    notify(el, "input");
}

/// File input under a drop zone; dropping a file on it fills the input natively.
#[component]
fn FilePicker(
    field: String,
    desc_id: Option<String>,
    required: bool,
    max_size: u64,
) -> impl IntoView {
    let t = texts();
    let input = NodeRef::<html::Input>::new();
    // browsers report the picked file as "C:\fakepath\name"
    let picked = RwSignal::new(None::<String>);
    let on_change = move |_| {
        let name = input.get().map(|el| el.value()).unwrap_or_default();
        let name = name
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or_default()
            .to_owned();
        picked.set((!name.is_empty()).then_some(name));
    };
    let clear = move |_| {
        if let Some(el) = input.get() {
            el.set_value("");
            notify(&el, "change");
        }
    };
    let badge = move || {
        picked
            .get()
            .and_then(|n| n.rsplit_once('.').map(|(_, ext)| ext.to_uppercase()))
            .filter(|ext| (1..=4).contains(&ext.len()))
            .unwrap_or_else(|| t.file_badge.into())
    };

    view! {
        <div class="upload">
            <div class="upload__zone" hidden=move || picked.get().is_some()>
                <input node_ref=input id=field.clone() name=field class="upload__input" type="file"
                    required=required aria-describedby=desc_id on:change=on_change/>
                <svg width="24" height="24" viewBox="0 0 20 20" fill="none" stroke="currentColor"
                    stroke-width="2" aria-hidden="true">
                    <path d="M10 13V3.5M6 7.5l4-4 4 4M3.5 13v3.5h13V13"></path>
                </svg>
                <span>{t.drop_file} <span class="upload__browse">{t.browse}</span></span>
                <span class="question__hint">{(t.up_to_mb)(max_size >> 20)}</span>
            </div>
            <div class="upload__file" hidden=move || picked.get().is_none()>
                <span class="upload__badge" aria-hidden="true">{badge}</span>
                <span class="upload__info">
                    <span class="upload__name">{move || picked.get()}</span>
                    <span class="question__hint">{t.sent_with_answers}</span>
                </span>
                <button type="button" class="upload__remove" aria-label=t.remove_file on:click=clear>
                    <svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor"
                        stroke-width="2" aria-hidden="true"><path d="M4.5 4.5l9 9M13.5 4.5l-9 9"></path></svg>
                </button>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::numeric;

    #[test]
    fn numeric_keeps_plain_decimals() {
        assert_eq!(numeric("qweqw", true, 2), "");
        assert_eq!(numeric("-1.5", true, 2), "-1.5");
        assert_eq!(numeric("1e5", true, 2), "15");
        assert_eq!(numeric("+1 000,5", true, 2), "10005");
        assert_eq!(numeric("1-2", true, 0), "12");
        assert_eq!(numeric("-3", false, 0), "3");
        assert_eq!(numeric("1.2.3", true, 2), "1.23");
        assert_eq!(numeric("1.5", true, 0), "15");
        assert_eq!(numeric("١٢", true, 0), "");
    }
}
