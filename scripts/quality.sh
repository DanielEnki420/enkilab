#!/usr/bin/env bash
# Execute from repository root with GNU timeout, gitleaks and osv-scanner on PATH.
set -euo pipefail
export ASTRO_TELEMETRY_DISABLED=1
timeout 60 cargo fmt --all -- --check
timeout 300 cargo clippy --workspace --all-targets --locked -- -D warnings
timeout 180 cargo test --workspace --locked
timeout 300 npm ci
timeout 60 node scripts/responsive-images.mjs --verify
timeout 120 npm run check
timeout 180 npm run build
timeout 180 cargo build --locked
timeout 30 target/debug/enkilab-check dist dist
timeout 180 python3 tests/functional.py
timeout 180 osv-scanner scan source --lockfile Cargo.lock --lockfile package-lock.json
timeout 120 gitleaks git --log-opts=--all --redact .
# Scan all project sources including pending files, plus the actual public artifact.
scan=$(mktemp -d)
trap 'rm -rf "$scan"' EXIT
git ls-files -co --exclude-standard -z | tar -cf - --null -T - | tar -xf - -C "$scan"
timeout 120 gitleaks dir --redact "$scan"
timeout 120 gitleaks dir --redact dist
