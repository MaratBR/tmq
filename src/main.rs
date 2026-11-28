#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use axum::extract::{DefaultBodyLimit, Request};
    use axum::http::{HeaderValue, header};
    use axum::middleware::{self, Next};
    use axum::routing::get;
    use leptos::config::Env;
    use leptos::prelude::*;
    use leptos_axum::{LeptosRoutes, generate_route_list};
    use tmq::backend::{
        AppState,
        accounts::AccountService,
        bootstrap,
        config::Config,
        db,
        files::FileStore,
        page_cache,
        site::{SiteService, robots},
        surveys::{SurveyService, limits},
    };
    use tmq::ui::{App, shell};
    use tower_http::compression::CompressionLayer;
    use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
    use tracing::{Level, info};
    use tracing_subscriber::EnvFilter;

    let conf = get_configuration(None).expect("leptos config");
    let leptos_options = conf.leptos_options;

    // One line per request is logged at debug: on by default in dev, off in prod.
    // RUST_LOG overrides, e.g. RUST_LOG=debug or RUST_LOG=info,tower_http=debug
    let default_filter = match leptos_options.env {
        Env::DEV => "info,tower_http=debug",
        Env::PROD => "info",
    };
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| default_filter.into()),
        )
        .init();
    let addr = leptos_options.site_addr;

    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://tmq.db".into());
    let pool = db::connect(&db_url).await.expect("open database");

    let config = Config::load().expect("read config");
    let files = match &config.files {
        Some(c) => Some(FileStore::open(&c.dir).await.expect("open file store")),
        None => {
            info!("no [files] in config: file uploads off");
            None
        }
    };

    let site = SiteService::load(pool.clone(), config.hide_from_search_engines)
        .await
        .expect("load site settings");

    let state = AppState {
        accounts: AccountService::new(pool.clone()),
        site,
        surveys: SurveyService::new(pool, files),
        // Off in dev so sign-in works over plain http from other LAN devices.
        // Set COOKIE_SECURE=false only for plain-http deploys on a trusted network.
        cookie_secure: std::env::var("COOKIE_SECURE")
            .map_or(leptos_options.env == Env::PROD, |v| v != "false"),
        default_lang: config.default_lang(),
    };

    bootstrap::run(&state).await;

    let site = state.site.clone();
    let cache_state = state.clone();
    let robots_site = state.site.clone();
    let download_state = state.clone();
    let app = Router::new()
        .route(
            tmq::api::admin::DATABASE_PATH,
            get(move |headers: axum::http::HeaderMap| {
                tmq::api::admin::database_download(download_state.clone(), headers)
            }),
        )
        .route(
            "/robots.txt",
            get(move || {
                let hide = robots_site.get().hide_from_search;
                async move {
                    (
                        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
                        robots::robots_txt(hide),
                    )
                }
            }),
        )
        .leptos_routes_with_context(
            &leptos_options,
            generate_route_list(App),
            {
                let state = state.clone();
                move || provide_context(state.clone())
            },
            {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            },
        )
        // unknown paths render the app's not-found page, which needs the state too
        .fallback(leptos_axum::file_and_error_handler_with_context(
            move || provide_context(state.clone()),
            shell,
        ))
        // survey pages: revalidated by ETag, 304 while unchanged
        .layer(middleware::from_fn(move |req: Request, next: Next| {
            page_cache::survey_page(cache_state.clone(), req, next)
        }))
        // X-Robots-Tag: internal pages, or every page when the site hides from search
        .layer(middleware::from_fn(move |req: Request, next: Next| {
            let tag = robots::robots_tag(req.uri().path(), site.get().hide_from_search);
            async move {
                let mut res = next.run(req).await;
                if let Some(tag) = tag {
                    res.headers_mut()
                        .insert("x-robots-tag", HeaderValue::from_static(tag));
                }
                res
            }
        }))
        // survey answers carry files; the rest is form fields
        .layer(DefaultBodyLimit::max(limits::UPLOAD_SIZE + (1 << 20)))
        // brotli or gzip per Accept-Encoding; skips responses already encoded,
        // like the precompressed static files of a release build
        .layer(CompressionLayer::new())
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::DEBUG)),
        )
        .with_state(leptos_options);

    let listener = tokio::net::TcpListener::bind(&addr).await.expect("bind");
    for url in reachable(addr) {
        info!(url = %format_args!("http://{url}"), "listening");
    }
    axum::serve(listener, app.into_make_service())
        .await
        .expect("serve");
}

/// Where the server can be reached: the bound address, or for an all-hosts
/// bind, loopback and the likely LAN address.
#[cfg(feature = "ssr")]
fn reachable(addr: std::net::SocketAddr) -> Vec<std::net::SocketAddr> {
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};

    if !addr.ip().is_unspecified() {
        return vec![addr];
    }
    // Docker bridges and VPN tunnels hold private addresses too; home and office
    // networks mostly use 192.168/16, then 10/8, so rank by range.
    let rank = |ip: &Ipv4Addr| match ip.octets() {
        [192, 168, ..] => 0,
        [10, ..] => 1,
        _ => 2,
    };
    let lan = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|i| match i.ip() {
            IpAddr::V4(ip) if ip.is_private() => Some(ip),
            _ => None,
        })
        .min_by_key(rank);
    let port = addr.port();
    std::iter::once(Ipv4Addr::LOCALHOST)
        .chain(lan)
        .map(|ip| SocketAddr::new(ip.into(), port))
        .collect()
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // client entry is lib.rs::hydrate
}
