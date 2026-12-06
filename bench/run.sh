#!/usr/bin/env bash
# Times validatorjs-rs against validator.js on the same recorded inputs: every single-string call
# with default options, plus the (string, locale) calls of the locale validators. Both sides check
# each result against the recorded one first. Runs each side 3 times, interleaved, and keeps each
# function's best median. Needs Node 20+, Python 3 and a Rust toolchain.
# Usage: bench/run.sh [folder]   (the validator.js folder setup-original.sh made)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$here/.."
orig="${1:-$root/target/original/validator.js}"
out="$here/out"
[ -f "$orig/validator.js" ] || "$root/scripts/setup-original.sh" "$orig"
mkdir -p "$out"
rm -f "$out"/*.json
python3 "$here/extract.py" "$root/cases/cases.jsonl.gz" "$out/inputs.json"
target="${CARGO_TARGET_DIR:-$here/target}"
CARGO_TARGET_DIR="$target" cargo build --release -q --manifest-path "$here/Cargo.toml"
for i in 1 2 3; do
  node "$here/bench.js" "$orig/validator.js" "$out/inputs.json" > "$out/node-$i.json"
  "$target/release/validatorjs-bench" "$out/inputs.json" > "$out/rust-$i.json"
done
python3 "$here/compare.py" "$out"
