use crate::api::account::{ChangeUsername, DeleteAccount};
use crate::api::auth::{SignIn, SignOut, SignUp, current_user};
use crate::api::{ApiError, UserView};
use crate::ui::lang_picker::texts;
use leptos::prelude::*;

/// Signed-in user plus every action that can change who that is.
/// The user resource refetches when any of them completes.
#[derive(Clone, Copy)]
pub struct Auth {
    pub user: Resource<Result<Option<UserView>, ApiError>>,
    pub sign_in: ServerAction<SignIn>,
    pub sign_up: ServerAction<SignUp>,
    pub sign_out: ServerAction<SignOut>,
    pub change_username: ServerAction<ChangeUsername>,
    pub delete_account: ServerAction<DeleteAccount>,
}

impl Auth {
    pub fn new() -> Self {
        let sign_in = ServerAction::<SignIn>::new();
        let sign_up = ServerAction::<SignUp>::new();
        let sign_out = ServerAction::<SignOut>::new();
        let change_username = ServerAction::<ChangeUsername>::new();
        let delete_account = ServerAction::<DeleteAccount>::new();
        let user = Resource::new(
            move || {
                (
                    sign_in.version().get(),
                    sign_up.version().get(),
                    sign_out.version().get(),
                    change_username.version().get(),
                    delete_account.version().get(),
                )
            },
            |_| current_user(),
        );
        Self {
            user,
            sign_in,
            sign_up,
            sign_out,
            change_username,
            delete_account,
        }
    }
}

pub fn use_auth() -> Auth {
    expect_context()
}

/// Shown over the sign-in and sign-up forms, which stay visible but off, to a signed-in user.
#[component]
pub fn SignedInNote(username: String) -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    view! {
        <div class="auth__signed-in" role="status">
            <p class="auth__note">
                {t.signed_in_before}<strong>{username}</strong>{t.signed_in_after}
            </p>
            <ActionForm action=auth.sign_out attr:class="auth__sign-out">
                <button type="submit" class="button button--secondary">{t.sign_out}</button>
            </ActionForm>
        </div>
    }
}
