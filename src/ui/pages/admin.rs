use crate::api::admin::{AdminUserView, AdminView, SetAdmin, admin_overview};
use crate::ui::auth::CsrfField;
use crate::ui::color_picker::ColorPicker;
use crate::ui::form::FormStatus;
use crate::ui::lang_picker::texts;
use crate::ui::site::{THEMES, use_site};
use leptos::prelude::*;

/// Admins only; the server answers everyone else with the missing-page error.
#[component]
pub fn AdminPage() -> impl IntoView {
    let t = texts();
    let site = use_site();
    let set_admin = ServerAction::<SetAdmin>::new();
    let overview = Resource::new(
        move || (site.save.version().get(), set_admin.version().get()),
        |_| admin_overview(),
    );
    view! {
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                match overview.await {
                    Ok(view) => view! { <Dashboard view set_admin/> }.into_any(),
                    Err(e) => view! { <p class="page__empty">{e.message(t)}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}

#[component]
fn Dashboard(view: AdminView, set_admin: ServerAction<SetAdmin>) -> impl IntoView {
    let t = texts();
    let save = use_site().save;
    let saved = Signal::derive(move || save.value().get().map(|r| r.map(|_| ())));
    let settings = view.settings;
    let primary = RwSignal::new(settings.primary_color.clone());
    let stats = [
        (view.users_count, t.count_users),
        (view.surveys_count, t.count_surveys),
        (view.responses_count, t.count_responses),
    ]
    .map(|(n, label)| {
        view! {
            <li class="admin__stat card">
                <span class="admin__stat-value">{n}</span>
                <span class="admin__stat-label">{label}</span>
            </li>
        }
    });
    let users = view
        .users
        .into_iter()
        .map(|user| view! { <UserRow user set_admin/> })
        .collect_view();

    view! {
        <div class="admin">
            <h1 class="admin__title">{t.admin_title}</h1>
            <ul class="admin__stats">{stats}</ul>

            <section class="admin__section card">
                <h2 class="admin__heading">{t.site_settings}</h2>
                <ActionForm action=save attr:class="form">
                    <CsrfField/>
                    <label class="field">
                        <span class="field__label">{t.site_name}</span>
                        <input class="textbox" type="text" name="site_name"
                            value=settings.site_name required maxlength="60"/>
                        <span class="field__hint">{t.site_name_hint}</span>
                    </label>
                    <label class="switch">
                        <input class="switch__input" type="checkbox" role="switch"
                            name="allow_sign_up" checked=settings.allow_sign_up/>
                        <span class="switch__track" aria-hidden="true"></span>
                        <span class="switch__text">
                            {t.allow_sign_up}
                            <span class="field__hint">{t.allow_sign_up_hint}</span>
                        </span>
                    </label>
                    <label class="switch">
                        <input class="switch__input" type="checkbox" role="switch"
                            name="hide_from_search" checked=settings.hide_from_search/>
                        <span class="switch__track" aria-hidden="true"></span>
                        <span class="switch__text">
                            {t.hide_from_search}
                            <span class="field__hint">{t.hide_from_search_hint}</span>
                        </span>
                    </label>
                    <label class="field">
                        <span class="field__label">{t.theme}</span>
                        <select class="textbox textbox--select" name="theme">
                            {THEMES
                                .map(|(code, name)| {
                                    view! {
                                        <option value=code selected=settings.theme == code>
                                            {name}
                                        </option>
                                    }
                                })
                                .collect_view()}
                        </select>
                        <span class="field__hint">{t.theme_hint}</span>
                    </label>
                    <div class="field">
                        <span class="field__label">{t.primary_color}</span>
                        <ColorPicker value=primary on_pick=move |c| primary.set(c)
                            label=t.primary_color name="primary_color"/>
                        <span class="field__hint">{t.primary_color_hint}</span>
                    </div>
                    <label class="switch">
                        <input class="switch__input" type="checkbox" role="switch"
                            name="survey_colors" checked=settings.survey_colors/>
                        <span class="switch__track" aria-hidden="true"></span>
                        <span class="switch__text">
                            {t.survey_colors}
                            <span class="field__hint">{t.survey_colors_hint}</span>
                        </span>
                    </label>
                    <FormStatus result=saved success=t.settings_saved/>
                    <button type="submit" class="button button--primary"
                        disabled=move || save.pending().get()>{t.save_settings}</button>
                </ActionForm>
            </section>

            <section class="admin__section card">
                <h2 class="admin__heading">{t.count_users}</h2>
                <FormStatus result=set_admin.value()/>
                <ul class="admin__users">{users}</ul>
            </section>
        </div>
    }
}

#[component]
fn UserRow(user: AdminUserView, set_admin: ServerAction<SetAdmin>) -> impl IntoView {
    let t = texts();
    let (role, role_class) = if user.admin {
        (t.role_admin, "admin__role admin__role--admin")
    } else {
        (t.role_user, "admin__role")
    };
    // nobody changes their own role
    let action = (!user.you).then(|| {
        let label = if user.admin {
            t.remove_admin
        } else {
            t.make_admin
        };
        view! {
            <ActionForm action=set_admin attr:class="admin__user-form">
                <CsrfField/>
                <input type="hidden" name="user_id" value=user.id/>
                <input type="hidden" name="admin" value=(!user.admin).to_string()/>
                <button type="submit" class="button button--link"
                    disabled=move || set_admin.pending().get()>{label}</button>
            </ActionForm>
        }
    });
    view! {
        <li class="admin__user">
            <span class="admin__user-name">
                {user.username}
                {user.you.then(|| view! { " " <span class="admin__you">{t.you}</span> })}
            </span>
            <span class=role_class>{role}</span>
            {action}
        </li>
    }
}
