use crate::api::site::site_info;
use crate::ui::auth::{SignedInNote, use_auth};
use crate::ui::form::FormStatus;
use crate::ui::lang_picker::texts;
use leptos::prelude::*;

/// The form, or a note when an admin turned sign-ups off. A signed-in user sees the form
/// off, under a note with a sign-out button.
#[component]
pub fn SignUpPage() -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    let site = Resource::new(|| (), |_| site_info());
    view! {
        <section class="auth card">
            <h1 class="auth__title">{t.sign_up}</h1>
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    let user = auth.user.await.ok().flatten();
                    match site.await {
                        Ok(site) if !site.allow_sign_up => {
                            view! { <p class="auth__note">{t.sign_ups_closed}</p> }.into_any()
                        }
                        _ => {
                            let off = user.is_some();
                            view! {
                                {user.map(|u| view! { <SignedInNote username=u.username/> })}
                                <SignUpForm off/>
                            }
                            .into_any()
                        }
                    }
                })}
            </Transition>
            <p class="auth__switch">{t.have_account} <a href="/sign-in">{t.sign_in}</a></p>
        </section>
    }
}

#[component]
fn SignUpForm(off: bool) -> impl IntoView {
    let action = use_auth().sign_up;
    let t = texts();
    view! {
        <ActionForm action attr:class="form">
            <fieldset class="form__fields" disabled=off>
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
            </fieldset>
        </ActionForm>
    }
}
