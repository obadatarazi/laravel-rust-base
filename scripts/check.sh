#!/usr/bin/env bash
# Everything CI checks, on your machine. Run from anywhere: `scripts/check.sh`.
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n==> %s\n' "$*"; }

step "Format (app + OpenAPI crate)"
cargo fmt --check
(cd crates/api_openapi && cargo fmt --check)

step "Clippy, warnings are errors (app + OpenAPI crate)"
cargo clippy --all-targets -- -D warnings
cargo clippy --manifest-path crates/api_openapi/Cargo.toml --all-targets -- -D warnings

step "OpenAPI crate tests"
cargo test --manifest-path crates/api_openapi/Cargo.toml

step "App tests (API, docs vs route:list, i18n, examples)"
cargo test

step "docs/openapi.json is up to date"
if command -v laravel > /dev/null; then
    laravel openapi:generate --check
else
    echo "laravel CLI not found; tests/docs.rs already compared docs/openapi.json."
fi

printf '\nAll checks passed.\n'
