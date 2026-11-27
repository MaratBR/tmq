use crate::ui::auth::use_auth;
use crate::ui::form::FormStatus;
use crate::ui::lang_picker::texts;
use leptos::prelude::*;

#[component]
pub fn SignUpPage() -> impl IntoView {
    let action = use_auth().sign_up;
    let t = texts();
    view! {
        <section class="auth card">
            <h1 class="auth__title">{t.sign_up}</h1>
            <ActionForm action attr:class="form">
                <label class="field">
                    <span class="field__label">{t.username}</span>
                    <input class="textbox" type="text" name="username"
                        autocomplete="username" required minlength="3" maxlength="32"
                        pattern="[A-Za-z0-9_\\-]+"/>
                    <span class="field__hint">{t.username_hint}</span>
                </label>
                <label class="field">
                    <span class="field__label">{t.password}</span>
                    <input class="textbox" type="password" name="password"
                        autocomplete="new-password" required minlength="8" maxlength="128"/>
                    <span class="field__hint">{t.password_hint}</span>
                </label>
                <FormStatus result=action.value()/>
                <button type="submit" class="button button--primary"
                    disabled=move || action.pending().get()>{t.create_account}</button>
            </ActionForm>
            <p class="auth__switch">{t.have_account} <a href="/sign-in">{t.sign_in}</a></p>
        </section>
    }
}
