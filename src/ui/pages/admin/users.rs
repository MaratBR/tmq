use super::AdminOnly;
use crate::api::admin::{AdminUserView, CreateUser, RoleView, SetRole, admin_users};
use crate::ui::auth::CsrfField;
use crate::ui::form::FormStatus;
use crate::ui::lang_picker::texts;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_query_map;

/// Users newest first, a page at a time (`?page=`, 1-based), with their roles and
/// its actions, and a form to add one.
#[component]
pub fn AdminUsersPage() -> impl IntoView {
    let t = texts();
    let set_role = ServerAction::<SetRole>::new();
    let create = ServerAction::<CreateUser>::new();
    let query = use_query_map();
    let page = move || query.with(|q| q.get_str("page").and_then(|p| p.parse().ok()).unwrap_or(1));
    let users = Resource::new(
        move || (page(), set_role.version().get(), create.version().get()),
        |(page, ..)| admin_users(page),
    );
    view! {
        <AdminOnly>
            <h1 class="admin__title">{t.count_users}</h1>
        </AdminOnly>
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                match users.await {
                    Ok(found) => {
                        let rows = found
                            .users
                            .into_iter()
                            .map(|user| view! { <UserRow user set_role/> })
                            .collect_view();
                        view! {
                            <section class="admin__section card">
                                <FormStatus result=set_role.value()/>
                                <ul class="admin__users">{rows}</ul>
                                <Pager page=found.page pages=found.pages/>
                            </section>
                        }
                        .into_any()
                    }
                    Err(e) => view! { <p class="page__empty">{e.message(t)}</p> }.into_any(),
                }
            })}
        </Transition>
        // outside the list, so refreshing it keeps what is typed here
        <AdminOnly>
            <AddUser create/>
        </AdminOnly>
    }
}

/// Previous and next page links, shown when there is more than one page.
#[component]
fn Pager(page: u32, pages: u32) -> impl IntoView {
    let t = texts();
    let link = move |to: u32, label: &'static str| {
        let href = format!("/admin/users?page={to}");
        if (1..=pages).contains(&to) {
            view! { <A href attr:class="button button--link pager__link">{label}</A> }.into_any()
        } else {
            view! { <span class="pager__link pager__link--off" aria-disabled="true">{label}</span> }
                .into_any()
        }
    };
    (pages > 1).then(|| {
        view! {
            <nav class="pager" aria-label=t.pages>
                {link(page.wrapping_sub(1), t.page_previous)}
                <span class="pager__status" aria-current="page">{(t.page_of)(page, pages)}</span>
                {link(page + 1, t.page_next)}
            </nav>
        }
    })
}

#[component]
fn UserRow(user: AdminUserView, set_role: ServerAction<SetRole>) -> impl IntoView {
    let t = texts();
    let (role, role_class) = match user.role {
        RoleView::User => (t.role_user, "admin__role"),
        RoleView::Admin => (t.role_admin, "admin__role admin__role--admin"),
        RoleView::Banned => (t.role_banned, "admin__role admin__role--banned"),
    };
    // nobody changes their own role
    let actions = (!user.you).then(|| {
        let id = user.id;
        let button = move |to: RoleView, label: &'static str| {
            let class = if to == RoleView::Banned {
                "button button--link admin__ban"
            } else {
                "button button--link"
            };
            view! {
                <ActionForm action=set_role attr:class="admin__user-form">
                    <CsrfField/>
                    <input type="hidden" name="user_id" value=id/>
                    <input type="hidden" name="role" value=to.code()/>
                    <button type="submit" class=class
                        disabled=move || set_role.pending().get()>{label}</button>
                </ActionForm>
            }
        };
        let buttons = match user.role {
            RoleView::User => vec![
                button(RoleView::Admin, t.make_admin),
                button(RoleView::Banned, t.ban),
            ],
            RoleView::Admin => vec![
                button(RoleView::User, t.remove_admin),
                button(RoleView::Banned, t.ban),
            ],
            RoleView::Banned => vec![button(RoleView::User, t.unban)],
        };
        view! { <div class="admin__actions">{buttons}</div> }
    });
    let initial = user
        .username
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    view! {
        <li class="admin__user" class:admin__user--banned=user.role == RoleView::Banned>
            <span class="admin__avatar" aria-hidden="true">{initial}</span>
            <span class="admin__user-name">
                {user.username}
                {user.you.then(|| view! { " " <span class="admin__you">{t.you}</span> })}
            </span>
            <span class=role_class>{role}</span>
            {actions}
        </li>
    }
}

#[component]
fn AddUser(create: ServerAction<CreateUser>) -> impl IntoView {
    let t = texts();
    let form = NodeRef::<leptos::html::Form>::new();
    // empty the form once the user is added
    Effect::new(move |_| {
        if matches!(create.value().get(), Some(Ok(())))
            && let Some(form) = form.get()
        {
            form.reset();
        }
    });
    view! {
        <section class="admin__section card">
            <h2 class="admin__heading">{t.add_user}</h2>
            <p class="admin__text">{t.add_user_hint}</p>
            <ActionForm action=create node_ref=form attr:class="form">
                <CsrfField/>
                <div class="admin__fields">
                    <label class="field">
                        <span class="field__label">{t.username}</span>
                        <input class="textbox" type="text" name="username"
                            autocomplete="off" required minlength="3" maxlength="32"
                            pattern="[A-Za-z0-9_\\-]+"/>
                        <span class="field__hint">{t.username_hint}</span>
                    </label>
                    <label class="field">
                        <span class="field__label">{t.password}</span>
                        <input class="textbox" type="password" name="password"
                            autocomplete="new-password" required minlength="8" maxlength="128"/>
                        <span class="field__hint">{t.password_hint}</span>
                    </label>
                </div>
                <label class="switch">
                    <input class="switch__input" type="checkbox" role="switch" name="admin"/>
                    <span class="switch__track" aria-hidden="true"></span>
                    <span class="switch__text">
                        {t.new_user_admin}
                        <span class="field__hint">{t.new_user_admin_hint}</span>
                    </span>
                </label>
                <FormStatus result=create.value() success=t.user_added/>
                <button type="submit" class="button button--primary"
                    disabled=move || create.pending().get()>{t.add_user}</button>
            </ActionForm>
        </section>
    }
}
