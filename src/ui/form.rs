use crate::api::ApiError;
use crate::ui::lang_picker::texts;
use leptos::prelude::*;

/// Result line under a form: error, or optional success note.
#[component]
pub fn FormStatus(
    #[prop(into)] result: Signal<Option<Result<(), ApiError>>>,
    #[prop(optional)] success: Option<&'static str>,
) -> impl IntoView {
    let t = texts();
    move || match result.get() {
        Some(Err(e)) => {
            Some(view! { <p class="form__error" role="alert">{e.message(t)}</p> }.into_any())
        }
        Some(Ok(())) => {
            success.map(|msg| view! { <p class="form__success" role="status">{msg}</p> }.into_any())
        }
        None => None,
    }
}
