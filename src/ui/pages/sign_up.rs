use crate::ui::auth::use_auth;
use crate::ui::form::FormStatus;
use leptos::prelude::*;

#[component]
pub fn SignUpPage() -> impl IntoView {
    let action = use_auth().sign_up;
    view! {
        <section class="auth">
            <h1 class="auth__title">"Sign up"</h1>
            <ActionForm action attr:class="form">
                <label class="field">
                    <span class="field__label">"Username"</span>
                    <input class="field__input" type="text" name="username"
                        autocomplete="username" required minlength="3" maxlength="32"
                        pattern="[A-Za-z0-9_\\-]+"/>
                    <span class="field__hint">"3–32 letters, numbers, _ or -"</span>
                </label>
                <label class="field">
                    <span class="field__label">"Password"</span>
                    <input class="field__input" type="password" name="password"
                        autocomplete="new-password" required minlength="8" maxlength="128"/>
                    <span class="field__hint">"At least 8 characters"</span>
                </label>
                <FormStatus result=action.value()/>
                <button type="submit" class="button button--primary"
                    disabled=move || action.pending().get()>"Create account"</button>
            </ActionForm>
            <p class="auth__switch">"Have an account? " <a href="/sign-in">"Sign in"</a></p>
        </section>
    }
}
