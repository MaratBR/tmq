use crate::ui::lang_picker::texts;
use crate::ui::site::color_style;
use leptos::prelude::*;

/// Preset colors as `#rrggbb`, lowercase as `<input type="color">` writes them.
/// Their names are `Texts::preset_colors`, in the same order.
pub const PRESETS: [&str; 9] = [
    "#2f5bea", "#0e8a8a", "#1f8a4c", "#f2b200", "#e8590c", "#d92d20", "#d6336c", "#7c3aed",
    "#3f4652",
];

/// A row of preset swatches, then one more that opens the native picker for any other color.
/// The native picker holds the value and, given `name`, submits it, so a posting form works
/// before hydration too (the presets need hydration).
#[component]
pub fn ColorPicker(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] on_pick: Callback<String>,
    /// Names the group for screen readers.
    label: &'static str,
    #[prop(optional)] name: Option<&'static str>,
) -> impl IntoView {
    let t = texts();
    let custom = move || value.with(|v| !PRESETS.contains(&v.as_str()));
    let presets = PRESETS
        .into_iter()
        .zip(t.preset_colors)
        .map(|(hex, color_name)| {
            view! {
                <button type="button" class="swatch" style=color_style(hex)
                    aria-label=color_name title=color_name
                    aria-pressed=move || (value.get() == hex).to_string()
                    on:click=move |_| on_pick.run(hex.to_owned())></button>
            }
        })
        .collect_view();

    view! {
        <div class="swatches" role="group" aria-label=label>
            {presets}
            <span class="swatch swatch--custom" class:swatch--picked=custom
                style=move || custom().then(|| color_style(&value.get()))>
                <input class="swatch__input" type="color" name=name
                    aria-label=t.custom_color title=t.custom_color
                    value=value.get_untracked() prop:value=value
                    on:input=move |ev| on_pick.run(event_target_value(&ev))/>
            </span>
        </div>
    }
}
