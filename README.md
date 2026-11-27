# tmq

Self-hosted survey site. Make surveys, share them, read answers.

Rust end to end: [Leptos](https://leptos.dev) (SSR + hydration) on [Axum](https://github.com/tokio-rs/axum), SQLite via [sqlx](https://github.com/launchbadge/sqlx). Plain CSS with BEM.

## Dev

```sh
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos
cargo leptos watch        # http://127.0.0.1:4040
```

## Release

```sh
cargo leptos build --release
```

Ship `target/release/tmq` plus the `target/site` dir. Migrations run on start.

## Config (env)

| Var | Default | Note |
|---|---|---|
| `DATABASE_URL` | `sqlite://tmq.db` | Created if missing. |
| `LEPTOS_SITE_ADDR` | `127.0.0.1:4040` | Use `0.0.0.0:4040` to listen on all hosts. |
| `LEPTOS_SITE_ROOT` | `target/site` | Static assets dir. |
| `COOKIE_SECURE` | `true` | Set `false` only for plain-http deploys on a trusted network. |

## Layout

- `src/main.rs` – server boot, db, routes
- `src/auth.rs` – sign up / in / out server fns, cookie sessions
- `src/app.rs` – UI
- `style/main.css` – styles (BEM)
- `migrations/` – sql schema
