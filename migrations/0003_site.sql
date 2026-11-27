-- Site-wide settings, changed by admins. Exactly one row (id 1), created on
-- first start; hide_from_search starts from tmq.toml.
-- hide_from_search: 1 = ask search engines not to index the site
-- allow_sign_up: 1 = anyone may create an account
-- site_name: shown as the header brand and page title
CREATE TABLE site_settings (
    id               INTEGER PRIMARY KEY CHECK (id = 1),
    hide_from_search INTEGER NOT NULL DEFAULT 0,
    allow_sign_up    INTEGER NOT NULL DEFAULT 1,
    site_name        TEXT    NOT NULL DEFAULT 'tmq'
) STRICT;
