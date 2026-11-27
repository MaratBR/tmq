use crate::ui::lang_picker::texts;
use leptos::prelude::*;

/// Short note for signed-out visitors of a page that needs an account.
#[component]
pub fn SignInPrompt() -> impl IntoView {
    let t = texts();
    view! {
        <p class="page__empty"><a href="/sign-in">{t.surveys_sign_in}</a>{t.surveys_signed_out}</p>
    }
}
