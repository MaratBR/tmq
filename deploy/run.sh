#!/bin/sh
# Start tmq from a dist folder. Any variable already set wins.
# See README.md "Config (env)" for the full list.
cd "$(dirname "$0")" || exit 1
export LEPTOS_ENV="${LEPTOS_ENV:-PROD}"
export LEPTOS_SITE_ROOT="${LEPTOS_SITE_ROOT:-site}"
export LEPTOS_SITE_ADDR="${LEPTOS_SITE_ADDR:-127.0.0.1:4040}"
exec ./tmq "$@"
