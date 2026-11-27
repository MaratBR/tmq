# tmq

Self-hosted survey site. Leptos 0.8 (SSR + hydrate) on Axum, SQLite via sqlx 0.9.
Layout, env vars and `tmq.toml` are in README.md. Each layer has its own CLAUDE.md.

## Commands

```sh
cargo leptos watch                       # dev server, http://127.0.0.1:4040
cargo test --features ssr                # all tests (backend is ssr-only)
cargo clippy --features ssr --tests      # keep clean
cargo check --lib --features hydrate --target wasm32-unknown-unknown   # client build
cargo fmt
```

Plain `cargo test`/`cargo check` without a feature compiles almost nothing; always pick `ssr` or `hydrate`.

## Layers

`ui` → `api` (server fns) → `backend` (server only, behind `#[cfg(feature = "ssr")]`).
The ui never touches backend types; api converts between them.

## Rules

- Simplest design that fits; no traits or config for a single implementation.
- Migrations (`migrations/`) are edited in place, no backward compat, until the owner says otherwise.
  After editing one, delete your local `tmq.db*`: sqlx refuses changed migrations.
- Keep the schema compact: integer keys, `STRICT`, no redundant indexes. Comment column meaning in the SQL.
- User-facing messages are short plain sentences ending with a period.
- Update README.md when layout, config or env vars change.
