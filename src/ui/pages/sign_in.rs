use crate::ui::auth::use_auth;
use crate::ui::form::FormStatus;
use crate::ui::lang_picker::texts;
use leptos::prelude::*;

#[component]
pub fn SignInPage() -> impl IntoView {
    let action = use_auth().sign_in;
    let t = texts();
    view! {
        <section class="auth card">
            <h1 class="auth__title">{t.sign_in}</h1>
            <ActionForm action attr:class="form">
                <label class="field">
                    <span class="field__label">{t.username}</span>
                    <input class="textbox" type="text" name="username"
                        autocomplete="username" required/>
                </label>
                <label class="field">
                    <span class="field__label">{t.password}</span>
                    <input class="textbox" type="password" name="password"
                        autocomplete="current-password" required/>
                </label>
                <FormStatus result=action.value()/>
                <button type="submit" class="button button--primary"
                    disabled=move || action.pending().get()>{t.sign_in}</button>
            </ActionForm>
            <p class="auth__switch">{t.no_account} <a href="/sign-up">{t.sign_up}</a></p>
        </section>
    }
}
