#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use leptos::prelude::*;
    use leptos_axum::{LeptosRoutes, generate_route_list};
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
    use std::str::FromStr;
    use tmq::app::{App, shell};
    use tmq::auth::AppState;

    let conf = get_configuration(None).expect("leptos config");
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;

    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://tmq.db".into());
    let db_opts = SqliteConnectOptions::from_str(&db_url)
        .expect("bad DATABASE_URL")
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .connect_with(db_opts)
        .await
        .expect("open database");
    sqlx::migrate!().run(&pool).await.expect("run migrations");

    // Secure cookies need https (localhost is exempt). Set COOKIE_SECURE=false
    // only for plain-http deploys on a trusted network.
    let cookie_secure = std::env::var("COOKIE_SECURE").map_or(true, |v| v != "false");

    let state = AppState { pool, cookie_secure };
    let routes = generate_route_list(App);

    let app = Router::new()
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            {
                let state = state.clone();
                move || provide_context(state.clone())
            },
            {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(leptos_options);

    let listener = tokio::net::TcpListener::bind(&addr).await.expect("bind");
    leptos::logging::log!("listening on http://{addr}");
    axum::serve(listener, app.into_make_service()).await.expect("serve");
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // client entry is lib.rs::hydrate
}
