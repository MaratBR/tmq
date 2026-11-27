# Common tasks. `make` alone lists them.

DIST := dist
DB_FILES := tmq.db tmq.db-shm tmq.db-wal

.DEFAULT_GOAL := help
.PHONY: help setup dev build dist https test lint fmt check reset-db clean

help: ## List targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-10s %s\n", $$1, $$2}'

setup: ## Install the wasm target and cargo-leptos
	rustup target add wasm32-unknown-unknown
	cargo install --locked cargo-leptos

dev: ## Dev server with reload on port 4040, LAN included
	cargo leptos watch

build: ## Release build: target/release/tmq + target/site (static files also as .br/.gz)
	cargo leptos build --release --precompress

dist: build ## Deployable folder: dist/{tmq,site,run.sh}
	rm -rf $(DIST)
	mkdir -p $(DIST)
	cp target/release/tmq deploy/run.sh deploy/https.sh deploy/Caddyfile $(DIST)/
	cp -r target/site $(DIST)/site
	@echo "Ready: $(DIST)/. Start with $(DIST)/run.sh"

https: ## Serve dist/ on https://localhost:8443 (HTTP/1.1, 2, 3; needs caddy)
	$(DIST)/https.sh

test: ## All tests
	cargo test --features ssr

lint: ## Clippy (server) and a check of the wasm client
	cargo clippy --features ssr --tests -- -D warnings
	cargo check --lib --features hydrate --target wasm32-unknown-unknown

fmt: ## Format the code
	cargo fmt

check: ## What must pass before a commit: format, lint, test
	cargo fmt --check
	$(MAKE) lint test

reset-db: ## Delete the local dev database (after editing a migration)
	rm -f $(DB_FILES)

clean: ## Remove build output and dist
	cargo clean
	rm -rf $(DIST)
