#!/usr/bin/env bash
set -euo pipefail

echo '[flightmint] inventory'
./scripts/validate_inventory.sh
echo '[flightmint] format'
cargo fmt --all -- --check
echo '[flightmint] strict clippy'
cargo clippy --workspace --all-targets --all-features -- -D warnings
echo '[flightmint] tests'
cargo test --workspace --all-features
echo '[flightmint] release'
cargo build --workspace --all-features --release
echo '[flightmint] docs'
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
echo '[flightmint] packages'
cargo package --workspace --allow-dirty --list >/dev/null
echo '[flightmint] forbidden unsafe'
if rg -n 'unsafe[[:space:]]*\{' crates --glob '*.rs'; then echo 'unsafe block found' >&2; exit 1; fi
echo '[flightmint] RustSec'
cargo audit --deny warnings
echo '[flightmint] held-out benchmark'
cargo run --quiet -p probe-benchmark | tee evidence/benchmark-result.json
echo '[flightmint] fresh wasm'
rm -rf pkg
wasm-pack build crates/probe-wasm --target web --out-dir ../../pkg --release
echo '[flightmint] frontend'
npm ci --ignore-scripts
npm run typecheck
npm run lint
npm test
npm run build
npm audit --omit=dev
echo '[flightmint] animated SVG explainers'
test "$(find docs/assets -name '*.svg' | wc -l | tr -d ' ')" -eq 4
for svg in docs/assets/*.svg; do xmllint --noout "$svg"; rg -q '<animate ' "$svg"; rg -q '<title ' "$svg"; rg -q '<desc ' "$svg"; done
echo '[flightmint] browser journeys'
npm run e2e
echo '[flightmint] language inventory'
rust_lines="$(find crates -name '*.rs' -print0 | xargs -0 wc -l | tail -1 | awk '{print $1}')"
ts_lines="$(find src tests -name '*.ts' -print0 | xargs -0 wc -l | tail -1 | awk '{print $1}')"
js_files="$(find src tests -name '*.js' -print | wc -l | tr -d ' ')"
echo "Rust=$rust_lines TypeScript=$ts_lines handwritten_runtime_JavaScript_files=$js_files"
test "$rust_lines" -gt "$ts_lines"
test "$js_files" -eq 0
echo '[flightmint] PASS'
