-- Site-wide settings, changed by admins. Exactly one row (id 1), created on
-- first start; hide_from_search starts from tmq.toml.
-- hide_from_search: 1 = ask search engines not to index the site
-- allow_sign_up: 1 = anyone may create an account
-- site_name: shown as the header brand and page title
-- primary_color: interface accent as 0xRRGGBB (default 0x2f5bea, Blocky's blue)
-- survey_colors: 1 = surveys may show their own color instead of primary_color
-- theme: interface look for every page, 0 = Blocky, 1 = Station, 2 = Silk, 3 = Pane (default)
CREATE TABLE site_settings (
    id               INTEGER PRIMARY KEY CHECK (id = 1),
    hide_from_search INTEGER NOT NULL DEFAULT 0,
    allow_sign_up    INTEGER NOT NULL DEFAULT 1,
    site_name        TEXT    NOT NULL DEFAULT 'tmq',
    primary_color    INTEGER NOT NULL DEFAULT 3103722,
    survey_colors    INTEGER NOT NULL DEFAULT 1,
    theme            INTEGER NOT NULL DEFAULT 3
) STRICT;
