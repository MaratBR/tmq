use crate::api::UserView;
use crate::api::account::ChangePassword;
use crate::ui::auth::use_auth;
use crate::ui::form::FormStatus;
use leptos::prelude::*;
use leptos_router::components::Redirect;

#[component]
pub fn AccountPage() -> impl IntoView {
    let auth = use_auth();
    view! {
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                match auth.user.await {
                    Ok(Some(user)) => view! { <AccountSettings user/> }.into_any(),
                    Ok(None) => view! { <Redirect path="/sign-in"/> }.into_any(),
                    Err(e) => view! { <p class="page__empty">{e.to_string()}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}

#[component]
fn AccountSettings(user: UserView) -> impl IntoView {
    let auth = use_auth();
    let rename = auth.change_username;
    let delete = auth.delete_account;
    let change_password = ServerAction::<ChangePassword>::new();
    // each form's children closure takes its own copy
    let name = user.username;
    let (name_pw, name_del) = (name.clone(), name.clone());

    view! {
        <div class="account">
            <h1 class="account__title">"Account"</h1>

            <section class="account__section">
                <h2 class="account__heading">"Username"</h2>
                <ActionForm action=rename attr:class="form">
                    <label class="field">
                        <span class="field__label">"New username"</span>
                        <input class="field__input" type="text" name="username"
                            value=name autocomplete="username"
                            required minlength="3" maxlength="32" pattern="[A-Za-z0-9_\\-]+"/>
                    </label>
                    <FormStatus result=rename.value() success="Username changed."/>
                    <button type="submit" class="button button--primary"
                        disabled=move || rename.pending().get()>"Save username"</button>
                </ActionForm>
            </section>

            <section class="account__section">
                <h2 class="account__heading">"Password"</h2>
                <ActionForm action=change_password attr:class="form">
                    // lets password managers tie the password to this account
                    <input type="text" name="username" value=name_pw
                        autocomplete="username" hidden readonly/>
                    <label class="field">
                        <span class="field__label">"Current password"</span>
                        <input class="field__input" type="password" name="current_password"
                            autocomplete="current-password" required/>
                    </label>
                    <label class="field">
                        <span class="field__label">"New password"</span>
                        <input class="field__input" type="password" name="new_password"
                            autocomplete="new-password" required minlength="8" maxlength="128"/>
                        <span class="field__hint">"Signs you out on all other devices."</span>
                    </label>
                    <FormStatus result=change_password.value() success="Password changed."/>
                    <button type="submit" class="button button--primary"
                        disabled=move || change_password.pending().get()>"Change password"</button>
                </ActionForm>
            </section>

            <section class="account__section account__section--danger">
                <h2 class="account__heading">"Delete account"</h2>
                <p class="account__text">"Removes your account for good. This cannot be undone."</p>
                <ActionForm action=delete attr:class="form">
                    // lets password managers tie the password to this account
                    <input type="text" name="username" value=name_del
                        autocomplete="username" hidden readonly/>
                    <label class="field">
                        <span class="field__label">"Password"</span>
                        <input class="field__input" type="password" name="password"
                            autocomplete="current-password" required/>
                    </label>
                    <FormStatus result=delete.value()/>
                    <button type="submit" class="button button--danger"
                        disabled=move || delete.pending().get()>"Delete my account"</button>
                </ActionForm>
            </section>
        </div>
    }
}
