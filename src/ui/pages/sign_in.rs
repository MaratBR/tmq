use crate::ui::auth::use_auth;
use crate::ui::form::FormStatus;
use leptos::prelude::*;

#[component]
pub fn SignInPage() -> impl IntoView {
    let action = use_auth().sign_in;
    view! {
        <section class="auth">
            <h1 class="auth__title">"Sign in"</h1>
            <ActionForm action attr:class="form">
                <label class="field">
                    <span class="field__label">"Username"</span>
                    <input class="field__input" type="text" name="username"
                        autocomplete="username" required/>
                </label>
                <label class="field">
                    <span class="field__label">"Password"</span>
                    <input class="field__input" type="password" name="password"
                        autocomplete="current-password" required/>
                </label>
                <FormStatus result=action.value()/>
                <button type="submit" class="button button--primary"
                    disabled=move || action.pending().get()>"Sign in"</button>
            </ActionForm>
            <p class="auth__switch">"No account? " <a href="/sign-up">"Sign up"</a></p>
        </section>
    }
}
