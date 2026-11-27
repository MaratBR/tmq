use crate::api::ApiError;
use leptos::prelude::*;

/// Result line under a form: error, or optional success note.
#[component]
pub fn FormStatus(
    #[prop(into)] result: Signal<Option<Result<(), ApiError>>>,
    #[prop(optional)] success: Option<&'static str>,
) -> impl IntoView {
    move || match result.get() {
        Some(Err(e)) => {
            Some(view! { <p class="form__error" role="alert">{e.to_string()}</p> }.into_any())
        }
        Some(Ok(())) => {
            success.map(|msg| view! { <p class="form__success" role="status">{msg}</p> }.into_any())
        }
        None => None,
    }
}
