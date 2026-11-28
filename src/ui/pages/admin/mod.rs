//! Admin area: a sidebar of sections beside the open one. Each section loads its own
//! data from an admins-only server fn, which answers everyone else with the
//! missing-page error (and status).

mod overview;
mod settings;
mod users;

pub use overview::AdminOverviewPage;
pub use settings::AdminSettingsPage;
pub use users::AdminUsersPage;

use crate::ui::auth::use_auth;
use crate::ui::lang_picker::texts;
use leptos::prelude::*;
use leptos_router::components::{A, Outlet};

#[component]
pub fn AdminLayout() -> impl IntoView {
    let t = texts();
    let links = move || {
        [
            ("/admin", t.admin_overview, OVERVIEW),
            ("/admin/settings", t.site_settings, SETTINGS),
            ("/admin/users", t.count_users, USERS),
        ]
        .map(|(href, label, glyph)| {
            view! {
                <li>
                    <A href exact=true attr:class="admin__nav-link">
                        {icon(glyph)}
                        {label}
                    </A>
                </li>
            }
        })
    };
    view! {
        <div class="admin">
            <AdminOnly>
                <nav class="admin__nav" aria-label=t.admin_sections>
                    <p class="admin__nav-title">{t.admin_title}</p>
                    <ul class="admin__nav-list">{links()}</ul>
                </nav>
            </AdminOnly>
            <div class="admin__main">
                <Outlet/>
            </div>
        </div>
    }
}

/// Shown only to a signed-in admin, so the area looks absent to everyone else.
#[component]
fn AdminOnly(children: ChildrenFn) -> impl IntoView {
    let auth = use_auth();
    view! {
        <Transition fallback=|| ()>
            {move || {
                let children = children.clone();
                Suspend::new(async move {
                    let admin = matches!(auth.user.await, Ok(Some(user)) if user.admin);
                    admin.then(|| children())
                })
            }}
        </Transition>
    }
}

/// Sidebar glyphs, on the header's 16px grid.
const OVERVIEW: &str =
    "M2.5 2.5h4.5v4.5h-4.5zM9 2.5h4.5v4.5h-4.5zM2.5 9h4.5v4.5h-4.5zM9 9h4.5v4.5h-4.5z";
const SETTINGS: &str = "M2.5 4.5h6M11.5 4.5h2M2.5 11.5h2M7.5 11.5h6M11.5 4.5a1.5 1.5 0 1 1-3 0a1.5 1.5 0 1 1 3 0M7.5 11.5a1.5 1.5 0 1 1-3 0a1.5 1.5 0 1 1 3 0";
const USERS: &str = "M8 5.5a2.5 2.5 0 1 1-5 0a2.5 2.5 0 1 1 5 0M1.5 13.5c.5-2.5 2.1-3.75 4-3.75s3.5 1.25 4 3.75M10.5 3.25a2.25 2.25 0 0 1 0 4.5M12 9.9c1.3.5 2.2 1.7 2.5 3.6";

fn icon(path: &'static str) -> impl IntoView {
    view! {
        <svg class="admin__nav-icon" width="16" height="16" viewBox="0 0 16 16" fill="none"
            stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"
            aria-hidden="true">
            <path d=path/>
        </svg>
    }
}
