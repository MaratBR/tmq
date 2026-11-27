use crate::ui::auth::use_auth;
use crate::ui::lang_picker::texts;
use crate::ui::sign_in_prompt::SignInPrompt;
use crate::ui::survey_editor::{SurveyEditor, blank_draft};
use leptos::prelude::*;
use leptos_meta::Title;

/// Editor for a survey not saved yet. Saving opens its own editor page.
#[component]
pub fn NewSurveyPage() -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    view! {
        <Title text=t.new_survey/>
        <h1 class="surveys__title">{t.new_survey}</h1>
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                match auth.user.await {
                    Ok(Some(_)) => view! {
                        <SurveyEditor key=None draft=blank_draft() responses=0/>
                    }.into_any(),
                    Ok(None) => view! { <SignInPrompt/> }.into_any(),
                    Err(e) => view! { <p class="page__empty">{e.message(t)}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}
