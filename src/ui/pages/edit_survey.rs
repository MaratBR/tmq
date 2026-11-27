use crate::api::editor::survey_for_editing;
use crate::ui::auth::use_auth;
use crate::ui::lang_picker::texts;
use crate::ui::sign_in_prompt::SignInPrompt;
use crate::ui::survey_editor::SurveyEditor;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

/// Editor for one of the signed-in user's surveys.
#[component]
pub fn EditSurveyPage() -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    let params = use_params_map();
    let survey = Resource::new(
        move || params.read().get("key").unwrap_or_default(),
        survey_for_editing,
    );
    view! {
        <Title text=t.edit_survey/>
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                if !matches!(auth.user.await, Ok(Some(_))) {
                    return view! { <SignInPrompt/> }.into_any();
                }
                match survey.await {
                    Ok(view) => {
                        let public = format!("/s/{}", view.key);
                        view! {
                            <div class="surveys__head">
                                <h1 class="surveys__title">{t.edit_survey}</h1>
                                <a href=public class="surveys__link">{t.open_survey}</a>
                            </div>
                            <SurveyEditor key=Some(view.key) draft=view.draft responses=view.responses/>
                        }.into_any()
                    }
                    Err(e) => view! { <p class="page__empty">{e.message(t)}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}
