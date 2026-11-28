# api (server fns)

The boundary between ui and backend. Compiled for both targets; `#[server]` bodies run on the server only,
so backend imports must sit behind `#[cfg(feature = "ssr")]`.

- One file per area; every server fn returns `Result<_, ApiError>`.
- Get state with `session::state()`, the signed-in user with `session::require_user`.
- A server fn that changes something for a signed-in user takes a `csrf: String` argument and calls `session::check_csrf` after `require_user`/`require_admin`; ui forms add `<CsrfField/>`.
- Map each backend error enum into `ApiError` with a `From` impl in `error.rs`: user-fixable →
  `Rejected(msg)` worded with `language::texts()` (the request's language), internal →
  `ApiError::internal(e)` (logs, hides details). End with `.reply()` so the HTTP status matches.
- Send view types (`*View`, serde) to the ui, never backend domain types.
- File downloads (when added): send as attachment with `X-Content-Type-Options: nosniff`.
  Survey submit needs a body limit above `limits::UPLOAD_SIZE`.
