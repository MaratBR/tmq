use crate::ui::auth::{SignedInNote, use_auth};
use crate::ui::form::FormStatus;
use crate::ui::lang_picker::texts;
use leptos::prelude::*;

/// The form; off, under a note with a sign-out button, for a signed-in user.
#[component]
pub fn SignInPage() -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    view! {
        <section class="auth card">
            <h1 class="auth__title">{t.sign_in}</h1>
            <Transition fallback=|| view! { <SignInForm off=false/> }>
                {move || Suspend::new(async move {
                    let user = auth.user.await.ok().flatten();
                    let off = user.is_some();
                    view! {
                        {user.map(|u| view! { <SignedInNote username=u.username/> })}
                        <SignInForm off/>
                    }
                })}
            </Transition>
            <p class="auth__switch">{t.no_account} <a href="/sign-up">{t.sign_up}</a></p>
        </section>
    }
}

#[component]
fn SignInForm(off: bool) -> impl IntoView {
    let action = use_auth().sign_in;
    let t = texts();
    view! {
        <ActionForm action attr:class="form">
            <fieldset class="form__fields" disabled=off>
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
            </fieldset>
        </ActionForm>
    }
}
