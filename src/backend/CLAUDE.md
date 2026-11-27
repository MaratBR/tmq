# backend (server only)

Light DDD: one bounded context per dir (`accounts/`, `site/`, `surveys/`). Shared infra at this level:
`db.rs`, `crypto.rs`, `config.rs`, `files.rs`.

## Context shape

- Domain files: value objects and aggregates with the invariants (validation, normalization).
  Pure, no I/O; test them without a db.
- `service.rs`: use cases, the only entry point for `api`. Does authorization (owner checks
  return `NotFound`, never "forbidden") and capability checks (e.g. uploads off).
- `store.rs`: sqlx persistence, `pub(super)`. Concrete struct, no repo trait.
  Stored enum codes live here and are never renumbered.
- `error.rs`: context error enum. Data only, no user-facing wording (the api words errors in the
  reader's language): user-fixable cases are variants with the numbers they need (surveys:
  `Invalid`, `QuestionProblem`, `AnswerProblem`). `Display` is for logs.
- `mod.rs` re-exports the public surface.

## Invariants worth knowing

- Validate before storing: `NewSurvey::validate`, `Survey::check_answers`. The store trusts its
  input (e.g. number limits already at scale `decimals`).
- File bytes live in `FileStore`, rows in SQLite. `SurveyStore` keeps them in step: blobs are written
  before the transaction and removed if it fails; deletes collect storage keys and remove blobs after
  commit. SQL cascades alone leak blobs (known gap: deleting a user).
- `FileStore` is `None` when `tmq.toml` has no `[files]`: file questions are then refused.
- Survey revisions: every edit puts sections and questions in a new revision; responses record the one
  they answered. Older revisions stay while they have responses (their answers point at those questions).
  A response is stored only if the survey is still at the revision its answers were checked against.
- Number answers use `Decimal` (exact), stored as integers scaled by `10^decimals`.
- Hashing is CPU heavy: go through `crypto::hash_secret`/`verify_secret` (blocking pool).

## Tests

`db::test_pool()` gives a fresh in-memory db; `files::test_store()` a temp-dir store (keep the
returned `TestDir` alive). Service tests cover use cases end to end; domain tests cover rules.
