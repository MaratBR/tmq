# Tasks

Branch `worktree-primary-color`. The survey-revisions branch is already merged into it.

| Task | Status |
|------|--------|
| Primary color | Done (97e6ed6) |
| Survey page HTTP caching | Done (97e6ed6) |
| Conditional questions | Done |
| JWT cookie auth with CSRF | Done |
| 404 page missing app state | Done (bug fix) |
| Merge everything into main | Waiting for owner |

## Primary color
Site-wide color in admin settings, optional per-survey override in the editor.
Admin can turn off per-survey colors. Applied as `--color-primary` on `<html>`.

## Survey page HTTP caching
Survey pages are served with an ETag based on when the survey was last edited.
Unchanged pages are revalidated with a 304 (`page_cache` middleware).

## Conditional questions
A question shows only while all its conditions on earlier choice, switch or number answers
match; hidden questions are not required and their answers are dropped. Notes in
`docs/plans/conditional-questions.md`. Sample at `/s/3`. `migrations/0002_surveys.sql` was edited
in place: run `make reset-db`.

## JWT cookie auth with CSRF
- The session cookie holds an HS256 JWT (`sub`, `ver`, `iat`, `exp`); nothing is stored per session.
- The signing key is made on first use and kept in the `signing_key` table.
- `users.session_epoch` goes up on password change, which ends every session.
  The browser that changed the password gets a new token.
- Deleting a user also makes their tokens invalid.
- The CSRF token is an HMAC of the session token, sent in `UserView.csrf`.
  Every mutating server fn for signed-in users checks it.
  Sign-in, sign-up and survey answers need no token.
- `migrations/0001_auth.sql` was edited in place. Delete your local `tmq.db*`.

## 404 page missing app state
The fallback handler for unknown paths had no `AppState`, so the not-found page
lost the user and site settings. It now gets the same context as the routes.

## Merge into main
Main is behind this branch, and it fast-forwards. From the main checkout:
`git merge --ff-only worktree-primary-color`.
