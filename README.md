# tmq

Self-hosted survey site. Make surveys, share them, read answers.

Rust end to end: [Leptos](https://leptos.dev) (SSR + hydration) on [Axum](https://github.com/tokio-rs/axum), SQLite via [sqlx](https://github.com/launchbadge/sqlx). Plain CSS with BEM, themed: Pane (default), Blocky, Station and Silk, each light and dark.

## Dev

```sh
make setup        # once: wasm target + cargo-leptos
make dev          # port 4040 on all hosts, reloads on change; sign in as admin / admin
make check        # fmt, clippy, wasm check, tests
make reset-db     # after editing a migration (next start re-creates admin and sample surveys)
```

`make` lists every target. The dev server listens on the LAN too and logs both URLs
(localhost and its best guess at the LAN address), so you can open it from a phone.

## Release

```sh
make dist
```

Builds the release binary and puts it in `dist/` with its `site/` assets, `run.sh`, `https.sh` and `Caddyfile`.
Copy the folder to the server and start `run.sh`. It sets `LEPTOS_ENV=PROD`, `LEPTOS_SITE_ROOT=site`
and `LEPTOS_SITE_ADDR=127.0.0.1:4040` unless they are already set. Migrations run on start.

Responses are compressed with brotli or gzip, whichever the client accepts. Release builds
also store static files precompressed (`.br`, `.gz`) and serve those.

### HTTPS, HTTP/2, HTTP/3

`run.sh` serves plain HTTP/1.1. For TLS, HTTP/2 and HTTP/3, put [Caddy](https://caddyserver.com)
in front (`dnf install caddy`, or the release binary):

```sh
make dist https   # or dist/https.sh: tmq on 127.0.0.1:4040 + Caddy on https://localhost:8443
```

`dist/Caddyfile` uses a certificate from Caddy's own local CA. Browsers warn until you trust
it with `caddy trust`, and they switch to HTTP/3 only with a trusted certificate. For a public
server, replace `localhost` with your domain and drop the global options block: Caddy then gets
a real certificate and listens on 443 (TCP and UDP).

## Survey links

A survey's link `/s/<key>` takes optional query parameters:

| Param | Effect |
|---|---|
| `mode=slides` | One question at a time, with Back and Next. |
| `mode=sectioned` | One section at a time. |
| `focus=1` | No site header and small margins; kept on the thank-you page. |

For embedding, `/s/<key>?mode=slides&focus=1` in an `<iframe>` works down to about 320px wide.
Paged modes need the page script; without it the first step shows and the rest stay hidden.
Conditional questions also need it: without it, those waiting for an earlier answer stay hidden.

## Config (env)

| Var | Default | Note |
|---|---|---|
| `DATABASE_URL` | `sqlite://tmq.db` | Created if missing. |
| `LEPTOS_SITE_ADDR` | `127.0.0.1:4040` | Use `0.0.0.0:4040` to listen on all hosts (dev does). The bare binary defaults to `127.0.0.1:3000`. |
| `LEPTOS_SITE_ROOT` | `target/site` | Static assets dir. `run.sh` uses `site`. |
| `LEPTOS_ENV` | `DEV` | Set `PROD` in production (`run.sh` does). |
| `COOKIE_SECURE` | `true` in `PROD`, `false` in `DEV` | Set `false` only for plain-http deploys on a trusted network. |
| `RUST_LOG` | `info,tower_http=debug` in `DEV`, `info` in `PROD` | Log filter, e.g. `debug` or `info,tower_http=debug`. Logs go to stdout, one line per event with `key=value` fields. One line per request is logged at `debug` for `tower_http`, so dev shows it and prod does not. |
| `TMQ_CONFIG` | `tmq.toml` | Config file. Optional unless this var is set. |

First start on an empty database creates user `admin` with password `admin` and role admin, and sample
surveys with every question kind owned by it: `/s/0` in English, `/s/1` in Chinese, `/s/2` in Russian, and `/s/3` (English) with conditional questions. The server logs a warning on each start
until that password is changed (Account page). Change it before exposing the server.

Admins get an admin area with a sidebar of sections:

- Overview (`/admin`): user, survey and response counts, and a database download
  (`/admin/database`, a consistent SQLite copy named `tmq-YYYY-MM-DD.db`). It holds password hashes
  and the session signing key, so keep it private. Uploaded files are not in it.
- Site settings (`/admin/settings`): site name, sign-ups on or off, hide from search engines, theme, colors.
- Users (`/admin/users`, newest first, 50 a page, `?page=2` and on): make users admins or take it back, ban or unban them, and add accounts
  (also while sign-ups are closed). A banned user is signed out everywhere and cannot sign in; their
  surveys stay up. The site always keeps at least one admin, and nobody changes their own role.

## Config file (`tmq.toml`)

All settings optional.

```toml
# Interface language ("en" or "ru") for visitors who picked none in the header and whose
# browser asks for none we have. Default and fallback for an unknown code: "en".
language = "en"

# Starting value of the admin setting "Hide from search engines", used once when the
# site's settings are first created. Default: false.
hide_from_search_engines = false

# File uploads. Without it, surveys can't have file questions.
# Stub store: one file per upload in this local dir.
[files]
dir = ".data/files"
```

The repo's `tmq.toml` turns uploads on for dev (`.data/` is gitignored).

## Search engines

`/robots.txt` and an `X-Robots-Tag` header keep internal pages (admin, account, sign-in,
the survey editor, thank-you pages, server fns) out of search results; the home page and
surveys may be indexed. With the admin setting "Hide from search engines" on, every page
is `noindex, nofollow` and `robots.txt` disallows everything.

## Languages

The interface comes in English and Russian; survey content is shown as its owner wrote it.
Each request picks: the `tmq_lang` cookie (set by the header's language picker), else the best
match in the browser's `Accept-Language`, else `language` from `tmq.toml`.

## Layout

Light DDD on the backend: one module per bounded context.

```
src/
  main.rs              server boot
  i18n/                interface languages: Lang, Texts, one file per language
  backend/             server only
    config.rs          tmq.toml
    db.rs              connect + migrate
    crypto.rs          argon2id hashing, randomness (shared)
    bootstrap.rs       first start: default admin + sample surveys at /s/0 to /s/3
    files.rs           blob store for uploads (local dir stub)
    color.rs           Color (#rrggbb), shared by site and survey colors
    page_cache.rs      HTTP caching of survey pages: ETag from last edit, settings, visitor; 304
    accounts/          context: users, passwords, sessions
      user.rs          domain: Username, Password, Role, User
      session.rs       domain: SessionToken (JWT), SigningKey, CSRF tokens
      service.rs       use cases (register, sign in, change pw, delete, roles…)
      store.rs         sqlite persistence
    site/              context: site settings (name, sign-ups, search, theme, primary color), site counts, backups, robots rules
      settings.rs      domain: Settings, SiteName, Counts
      service.rs       use cases (load, get, update, counts)
      store.rs         sqlite persistence
    surveys/           context: surveys, sections, questions, responses
      survey.rs        domain: Survey aggregate, flags, question kinds, limits
      answer.rs        domain: Answer, Response, ClientInfo
      number.rs        domain: Decimal (exact number answers)
      file.rs          domain: Upload, FileInfo, Download
      access_key.rs    random public id, base62 in links
      service.rs       use cases (create, update, open, submit, responses…)
      store.rs         sqlite persistence
  api/                 server fns: ui <-> backend boundary, typed ApiError
    admin.rs           admin area (admins only): counts, settings, users (roles, bans, new accounts), database download
    site.rs            public site settings (name, sign-ups open)
    appearance.rs      light/dark choice (cookie)
    language.rs        request language: cookie, Accept-Language, config default
    survey.rs          answer a survey: load, submit (multipart)
    editor.rs          make surveys: list mine, load for editing, create, save, delete
  ui/                  Leptos pages and components
    pages/             one page per route: /surveys (mine), /surveys/new, /surveys/{key}/edit, /s/{key}…
    survey_editor.rs   survey editor form: sections, questions, reorder, save, delete
    question.rs        survey question controls
    lang_picker.rs     header language menu; `texts()` for the page's language
    site.rs            site name, primary color and theme for the shell, admin settings action
    draft.rs           unsent answers kept in the browser (localStorage, files in IndexedDB)
    answered.rs        surveys this browser answered (localStorage), for the second-response warning
    markdown.rs        safe Markdown rendering
style/main.css         BEM styles; themes Blocky (top token block); Station, Silk, Pane (default) (end, under data-theme)
public/fonts/          vendored webfonts (Inter, OFL), copied into the site root
deploy/run.sh          starts a dist folder with production defaults
deploy/https.sh        runs a dist folder behind Caddy (HTTPS, HTTP/2, HTTP/3)
deploy/Caddyfile       Caddy config: local self-signed CA, port 8443
Makefile               dev, check, dist and other tasks
migrations/            sql schema
docs/plans/            designs not built yet
```

## Themes, colors and caching

Admins pick the site's theme on the admin page: Blocky (flat paper cards, 2px ink borders),
Station (signal-grey ground, borderless white panels, survey sections drawn as stops on
a route line on wide screens), Silk (soft shadows, rounded panels, pill buttons, system font)
or Pane, the default (a faintly tinted ground, layered hairline panels, fields ringed in the accent, pill toggles). It is set as `<html data-theme>`; visitors still pick light
or dark.


Admins pick the site's primary color on the admin page, from nine presets or any color; text on it turns dark or light by
itself (`--color-on-primary` in `style/main.css`). With "Allow survey colors" on, a survey
owner can give a survey its own color in the editor; turning it off shows every survey in the
site color (stored survey colors are kept).

Survey pages (`/s/{key}`) are sent with `Cache-Control: private, no-cache`, an `ETag` and
`Last-Modified` (the survey's last edit). The browser revalidates on each visit and gets
`304 Not Modified` until the survey, the site settings, the visitor's cookies or language,
or the running server (a restart) change.

## Test

```sh
cargo test --features ssr
```
