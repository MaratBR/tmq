#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use axum::extract::DefaultBodyLimit;
    use leptos::config::Env;
    use leptos::prelude::*;
    use leptos_axum::{LeptosRoutes, generate_route_list};
    use tmq::backend::{
        AppState,
        accounts::AccountService,
        config::Config,
        db, dev,
        files::FileStore,
        surveys::{SurveyService, limits},
    };
    use tmq::ui::{App, shell};

    let conf = get_configuration(None).expect("leptos config");
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;

    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://tmq.db".into());
    let pool = db::connect(&db_url).await.expect("open database");

    let config = Config::load().expect("read config");
    let files = match &config.files {
        Some(c) => Some(FileStore::open(&c.dir).await.expect("open file store")),
        None => {
            leptos::logging::log!("no [files] in config: file uploads off");
            None
        }
    };

    let state = AppState {
        accounts: AccountService::new(pool.clone()),
        surveys: SurveyService::new(pool, files),
        // Set COOKIE_SECURE=false only for plain-http deploys on a trusted network.
        cookie_secure: std::env::var("COOKIE_SECURE").map_or(true, |v| v != "false"),
    };

    if leptos_options.env == Env::DEV {
        dev::seed(&state).await;
    }

    let app = Router::new()
        .leptos_routes_with_context(
            &leptos_options,
            generate_route_list(App),
            move || provide_context(state.clone()),
            {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler(shell))
        // survey answers carry files; the rest is form fields
        .layer(DefaultBodyLimit::max(limits::UPLOAD_SIZE + (1 << 20)))
        .with_state(leptos_options);

    let listener = tokio::net::TcpListener::bind(&addr).await.expect("bind");
    leptos::logging::log!("listening on http://{addr}");
    axum::serve(listener, app.into_make_service())
        .await
        .expect("serve");
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // client entry is lib.rs::hydrate
}
