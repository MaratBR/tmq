-- role: 0 user, 1 admin, 2 banned (may not sign in). Codes live in accounts/store.rs;
--   never renumber.
-- session_epoch: copied into each session token; bumping it ends every session
--   of the user (password change, ban).
CREATE TABLE users (
    id            INTEGER PRIMARY KEY,
    username      TEXT    NOT NULL UNIQUE COLLATE NOCASE,
    password_hash TEXT    NOT NULL,
    role          INTEGER NOT NULL DEFAULT 0,
    session_epoch INTEGER NOT NULL DEFAULT 0,
    created_at    INTEGER NOT NULL DEFAULT (unixepoch())
);

-- HMAC-SHA256 key signing session tokens (JWT in the cookie) and CSRF tokens.
-- One row, made on first use. Replacing it signs everyone out.
CREATE TABLE signing_key (
    id  INTEGER PRIMARY KEY CHECK (id = 1),
    key BLOB    NOT NULL
) STRICT;
