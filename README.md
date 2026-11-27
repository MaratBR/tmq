# tmq

Self-hosted survey site. Make surveys, share them, read answers.

Rust end to end: [Leptos](https://leptos.dev) (SSR + hydration) on [Axum](https://github.com/tokio-rs/axum), SQLite via [sqlx](https://github.com/launchbadge/sqlx). Plain CSS with BEM, themed (default theme: Blocky, light and dark).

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
| `TMQ_CONFIG` | `tmq.toml` | Config file. Optional unless this var is set. |

In dev (`cargo leptos watch`) the server seeds a sample survey with every question kind at
`/s/0`, owned by user `dev` (password `dev-password`).

## Config file (`tmq.toml`)

All sections optional.

```toml
# File uploads. Without it, surveys can't have file questions.
# Stub store: one file per upload in this local dir.
[files]
dir = ".data/files"
```

The repo's `tmq.toml` turns uploads on for dev (`.data/` is gitignored).

## Layout

Light DDD on the backend: one module per bounded context.

```
src/
  main.rs              server boot
  backend/             server only
    config.rs          tmq.toml
    db.rs              connect + migrate
    crypto.rs          argon2id hashing, randomness (shared)
    dev.rs             dev seed: sample survey at /s/0
    files.rs           blob store for uploads (local dir stub)
    accounts/          context: users, passwords, sessions
      user.rs          domain: Username, Password, User
      session.rs       domain: SessionToken
      service.rs       use cases (register, sign in, change pw, delete…)
      store.rs         sqlite persistence
    surveys/           context: surveys, sections, questions, responses
      survey.rs        domain: Survey aggregate, flags, question kinds, limits
      answer.rs        domain: Answer, Response, ClientInfo
      number.rs        domain: Decimal (exact number answers)
      file.rs          domain: Upload, FileInfo, Download
      access_key.rs    random public id, base62 in links
      service.rs       use cases (create, open, submit, responses…)
      store.rs         sqlite persistence
  api/                 server fns: ui <-> backend boundary, typed ApiError
    appearance.rs      light/dark choice (cookie)
    survey.rs          answer a survey: load, submit (multipart)
  ui/                  Leptos pages and components
    question.rs        survey question controls
    markdown.rs        safe Markdown rendering
style/main.css         theme tokens (Blocky) + BEM styles
migrations/            sql schema
```

## Test

```sh
cargo test --features ssr
```
