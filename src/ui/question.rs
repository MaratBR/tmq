//! One survey question as a form control. Answers go out as plain form fields
//! named by `QuestionView::field`, so the form also submits before hydration.
//! Values set from code fire the usual event (`draft::notify`), so the draft sees them.

use crate::api::survey::{KindView, QuestionView};
use crate::ui::draft::notify;
use crate::ui::markdown;
use leptos::html;
use leptos::prelude::*;

#[component]
pub fn Question(question: QuestionView) -> impl IntoView {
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
        {optional.then(|| view! { " " <span class="question__optional">"(optional)"</span> })}
    };
    let required = question.required;

    match question.kind {
        KindView::Choice { options, min, max } => view! {
            <fieldset class="question card" aria-describedby=desc_id>
                <legend class="question__label">{label}</legend>
                {description}
                <Choices field options min max required/>
            </fieldset>
        }
        .into_any(),
        kind => {
            let control = match kind {
                KindView::Text => view! {
                    <input id=field.clone() name=field.clone() class="textbox" type="text"
                        placeholder="Your answer" maxlength="10000"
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
                <div class="question card">
                    <label class="question__label" for=field>{label}</label>
                    {description}
                    {control}
                </div>
            }
            .into_any()
        }
    }
}

/// Radio tiles for one pick, else checkbox tiles that stop at `max`.
#[component]
fn Choices(field: String, options: Vec<String>, min: u8, max: u8, required: bool) -> impl IntoView {
    let single = min == 1 && max == 1;
    let picked = RwSignal::new(0u64);
    let count = move || picked.get().count_ones();
    let hint = (!single).then(|| {
        let rule = if min == max {
            format!("Choose {min}")
        } else {
            format!("Choose {min} to {max}")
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
    let range = match (&min, &max) {
        (Some(a), Some(b)) if a.starts_with('-') => Some(format!("{a} to {b}")),
        (Some(a), Some(b)) => Some(format!("{a}–{b}")),
        (Some(a), None) => Some(format!("at least {a}")),
        (None, Some(b)) => Some(format!("at most {b}")),
        (None, None) => None,
    };
    let hint = match (decimals, range) {
        (0, Some(r)) => format!("Whole number, {r}"),
        (0, None) => "Whole number".into(),
        (1, r) => with_range(r, "up to 1 decimal place"),
        (d, r) => with_range(r, &format!("up to {d} decimal places")),
    };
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
                <button type="button" class="stepper__button" aria-label="Decrease"
                    on:click=move |_| step(-1.0)>
                    <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor"
                        stroke-width="2" aria-hidden="true"><path d="M3 8h10"></path></svg>
                </button>
                <input node_ref=input id=field.clone() name=field class="stepper__input" type="text"
                    inputmode=mode autocomplete="off" placeholder="0" required=required
                    aria-describedby=described/>
                <button type="button" class="stepper__button" aria-label="Increase"
                    on:click=move |_| step(1.0)>
                    <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor"
                        stroke-width="2" aria-hidden="true"><path d="M3 8h10M8 3v10"></path></svg>
                </button>
            </div>
            <span id=hint_id class="question__hint">{hint}</span>
        </div>
    }
}

/// Decimal text without trailing fraction zeros: "40.0" -> "40".
fn plain(s: &str) -> String {
    match s.contains('.') {
        true => s.trim_end_matches('0').trim_end_matches('.').to_owned(),
        false => s.to_owned(),
    }
}

fn with_range(range: Option<String>, rule: &str) -> String {
    match range {
        Some(r) => format!("{r}, {rule}"),
        None => format!("{}{}", rule[..1].to_uppercase(), &rule[1..]),
    }
}

/// Checkbox shown as an on/off switch. Css draws the state.
#[component]
fn Switch(field: String, desc_id: Option<String>, required: bool) -> impl IntoView {
    view! {
        <label class="switch">
            <input id=field.clone() name=field class="switch__input" type="checkbox" role="switch"
                required=required aria-describedby=desc_id/>
            <span class="switch__track" aria-hidden="true"></span>
            <span class="switch__state switch__state--off" aria-hidden="true">"No"</span>
            <span class="switch__state switch__state--on" aria-hidden="true">"Yes"</span>
        </label>
    }
}

/// Markdown answer: write with a small toolbar, or preview.
#[component]
fn RichText(field: String, desc_id: Option<String>) -> impl IntoView {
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
                <div class="editor__tabs" role="tablist" aria-label="Editor mode">
                    <button type="button" role="tab" class="editor__tab"
                        aria-selected=move || (!preview.get()).to_string()
                        on:click=move |_| preview.set(false)>"Write"</button>
                    <button type="button" role="tab" class="editor__tab"
                        aria-selected=move || preview.get().to_string()
                        on:click=move |_| preview.set(true)>"Preview"</button>
                </div>
                <div class="editor__tools" hidden=preview>
                    {tool("Bold", "M5 3.5h5a3 3 0 010 6H5zM5 9.5h5.8a3 3 0 010 6H5z", Edit::Wrap("**"))}
                    {tool("Italic", "M8 3.5h6M4 14.5h6M11 3.5l-4 11", Edit::Wrap("_"))}
                    {tool("Link", "M7.5 10.5a3 3 0 004.2 0l2.6-2.6a3 3 0 00-4.2-4.2l-.9.9M10.5 7.5a3 3 0 00-4.2 0L3.7 10.1a3 3 0 004.2 4.2l.9-.9", Edit::Link)}
                    {tool("Bulleted list", "M7 4.5h8M7 9h8M7 13.5h8M3 4.5h.5M3 9h.5M3 13.5h.5", Edit::List)}
                    {tool("Code", "M6 5L2.5 9 6 13M12 5l3.5 4-3.5 4", Edit::Wrap("`"))}
                </div>
            </div>
            <textarea node_ref=area id=field.clone() name=field class="editor__input" rows="6"
                maxlength="10000" placeholder="Write your answer…" aria-describedby=desc_id
                hidden=preview on:input=move |ev| text.set(event_target_value(&ev))></textarea>
            <div class="editor__preview markdown" hidden=move || !preview.get()
                inner_html=move || if preview.get() { markdown::to_html(&text.get()) } else { String::new() }>
            </div>
            <div class="editor__foot">"Markdown supported"</div>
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
            .unwrap_or_else(|| "FILE".into())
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
                <span>"Drag a file here or " <span class="upload__browse">"browse"</span></span>
                <span class="question__hint">"Up to " {max_size >> 20} " MB"</span>
            </div>
            <div class="upload__file" hidden=move || picked.get().is_none()>
                <span class="upload__badge" aria-hidden="true">{badge}</span>
                <span class="upload__info">
                    <span class="upload__name">{move || picked.get()}</span>
                    <span class="question__hint">"Sent with your answers"</span>
                </span>
                <button type="button" class="upload__remove" aria-label="Remove file" on:click=clear>
                    <svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor"
                        stroke-width="2" aria-hidden="true"><path d="M4.5 4.5l9 9M13.5 4.5l-9 9"></path></svg>
                </button>
            </div>
        </div>
    }
}
