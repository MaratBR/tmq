use crate::api::UserView;
use crate::ui::auth::{CsrfField, use_auth};
use crate::ui::form::FormStatus;
use crate::ui::lang_picker::texts;
use leptos::prelude::*;
use leptos_router::components::Redirect;

#[component]
pub fn AccountPage() -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    view! {
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                match auth.user.await {
                    Ok(Some(user)) => view! { <AccountSettings user/> }.into_any(),
                    Ok(None) => view! { <Redirect path="/sign-in"/> }.into_any(),
                    Err(e) => view! { <p class="page__empty">{e.message(t)}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}

#[component]
fn AccountSettings(user: UserView) -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    let rename = auth.change_username;
    let delete = auth.delete_account;
    let change_password = auth.change_password;
    // each form's children closure takes its own copy
    let name = user.username;
    let (name_pw, name_del) = (name.clone(), name.clone());

    view! {
        <div class="account">
            <h1 class="account__title">{t.account}</h1>

            <section class="account__section card">
                <h2 class="account__heading">{t.username}</h2>
                <ActionForm action=rename attr:class="form">
                    <CsrfField/>
                    <label class="field">
                        <span class="field__label">{t.new_username}</span>
                        <input class="textbox" type="text" name="username"
                            value=name autocomplete="username"
                            required minlength="3" maxlength="32" pattern="[A-Za-z0-9_\\-]+"/>
                    </label>
                    <FormStatus result=rename.value() success=t.username_changed/>
                    <button type="submit" class="button button--primary"
                        disabled=move || rename.pending().get()>{t.save_username}</button>
                </ActionForm>
            </section>

            <section class="account__section card">
                <h2 class="account__heading">{t.password}</h2>
                <ActionForm action=change_password attr:class="form">
                    <CsrfField/>
                    // lets password managers tie the password to this account
                    <input type="text" name="username" value=name_pw
                        autocomplete="username" hidden readonly/>
                    <label class="field">
                        <span class="field__label">{t.current_password}</span>
                        <input class="textbox" type="password" name="current_password"
                            autocomplete="current-password" required/>
                    </label>
                    <label class="field">
                        <span class="field__label">{t.new_password}</span>
                        <input class="textbox" type="password" name="new_password"
                            autocomplete="new-password" required minlength="8" maxlength="128"/>
                        <span class="field__hint">{t.signs_out_others}</span>
                    </label>
                    <FormStatus result=change_password.value() success=t.password_changed/>
                    <button type="submit" class="button button--primary"
                        disabled=move || change_password.pending().get()>{t.change_password}</button>
                </ActionForm>
            </section>

            <section class="account__section account__section--danger card">
                <h2 class="account__heading">{t.delete_account}</h2>
                <p class="account__text">{t.delete_warning}</p>
                <ActionForm action=delete attr:class="form">
                    <CsrfField/>
                    // lets password managers tie the password to this account
                    <input type="text" name="username" value=name_del
                        autocomplete="username" hidden readonly/>
                    <label class="field">
                        <span class="field__label">{t.password}</span>
                        <input class="textbox" type="password" name="password"
                            autocomplete="current-password" required/>
                    </label>
                    <FormStatus result=delete.value()/>
                    <button type="submit" class="button button--danger"
                        disabled=move || delete.pending().get()>{t.delete_my_account}</button>
                </ActionForm>
            </section>
        </div>
    }
}
