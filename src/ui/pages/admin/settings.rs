use crate::api::admin::{SettingsView, admin_settings};
use crate::ui::auth::CsrfField;
use crate::ui::color_picker::ColorPicker;
use crate::ui::form::FormStatus;
use crate::ui::lang_picker::texts;
use crate::ui::site::{THEMES, use_site};
use leptos::prelude::*;

/// Site settings. A save updates the shell in place (`Site::save`).
#[component]
pub fn AdminSettingsPage() -> impl IntoView {
    let t = texts();
    let settings = Resource::new(|| (), |_| admin_settings());
    view! {
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                match settings.await {
                    Ok(settings) => view! { <SettingsForm settings/> }.into_any(),
                    Err(e) => view! { <p class="page__empty">{e.message(t)}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}

#[component]
fn SettingsForm(settings: SettingsView) -> impl IntoView {
    let t = texts();
    let save = use_site().save;
    let saved = Signal::derive(move || save.value().get().map(|r| r.map(|_| ())));
    let primary = RwSignal::new(settings.primary_color.clone());
    view! {
        <h1 class="admin__title">{t.site_settings}</h1>
        <section class="admin__section card">
            <ActionForm action=save attr:class="form">
                <CsrfField/>
                <label class="field">
                    <span class="field__label">{t.site_name}</span>
                    <input class="textbox" type="text" name="site_name"
                        value=settings.site_name required maxlength="60"/>
                    <span class="field__hint">{t.site_name_hint}</span>
                </label>
                <label class="switch">
                    <input class="switch__input" type="checkbox" role="switch"
                        name="allow_sign_up" checked=settings.allow_sign_up/>
                    <span class="switch__track" aria-hidden="true"></span>
                    <span class="switch__text">
                        {t.allow_sign_up}
                        <span class="field__hint">{t.allow_sign_up_hint}</span>
                    </span>
                </label>
                <label class="switch">
                    <input class="switch__input" type="checkbox" role="switch"
                        name="hide_from_search" checked=settings.hide_from_search/>
                    <span class="switch__track" aria-hidden="true"></span>
                    <span class="switch__text">
                        {t.hide_from_search}
                        <span class="field__hint">{t.hide_from_search_hint}</span>
                    </span>
                </label>
                <label class="field">
                    <span class="field__label">{t.theme}</span>
                    <select class="textbox textbox--select" name="theme">
                        {THEMES
                            .map(|(code, name)| {
                                view! {
                                    <option value=code selected=settings.theme == code>
                                        {name}
                                    </option>
                                }
                            })
                            .collect_view()}
                    </select>
                    <span class="field__hint">{t.theme_hint}</span>
                </label>
                <div class="field">
                    <span class="field__label">{t.primary_color}</span>
                    <ColorPicker value=primary on_pick=move |c| primary.set(c)
                        label=t.primary_color name="primary_color"/>
                    <span class="field__hint">{t.primary_color_hint}</span>
                </div>
                <label class="switch">
                    <input class="switch__input" type="checkbox" role="switch"
                        name="survey_colors" checked=settings.survey_colors/>
                    <span class="switch__track" aria-hidden="true"></span>
                    <span class="switch__text">
                        {t.survey_colors}
                        <span class="field__hint">{t.survey_colors_hint}</span>
                    </span>
                </label>
                <FormStatus result=saved success=t.settings_saved/>
                <button type="submit" class="button button--primary"
                    disabled=move || save.pending().get()>{t.save_settings}</button>
            </ActionForm>
        </section>
    }
}
