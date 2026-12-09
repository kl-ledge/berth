#!/bin/bash
# Full pre-commit gate; stops at the first failure.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

tools/win/berth-win cargo fmt --all -- --check
tools/win/berth-win cargo clippy --workspace --all-targets -- -D warnings
tools/win/berth-win cargo test --workspace
pnpm -r exec tsc --noEmit
pnpm exec eslint .
pnpm format:check
pnpm -r test
node --test "tools/new-widget/*.test.mjs" "tools/version/*.test.mjs" "tools/release/*.test.mjs"
pnpm release-version --check
