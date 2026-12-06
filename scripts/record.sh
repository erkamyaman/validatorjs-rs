#!/usr/bin/env bash
# Records validator.js again: its own test suite (mocha, through the adapter) plus the generated
# inputs (scripts/gen-inputs.mjs), with error messages compared and the clock pinned.
# Usage: scripts/record.sh [folder]
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
dest="${1:-$here/target/original/validator.js}"
"$here/scripts/setup-original.sh" "$dest"
cd "$dest"
tests=(test/validators.test.js test/sanitizers.test.js test/util.test.js test/exports.test.js 'test/validators/*.js')
rust-anything record rust/validator --module build/adapter.mjs --count 0 --messages --pin-clock \
  --inputs rust/validator/inputs.jsonl --from-tests -- \
  npx mocha --require @babel/register --reporter dot "${tests[@]}"
gzip -9 -c rust/validator/cases.jsonl > "$here/cases/cases.jsonl.gz"
echo "cases written to $here/cases/cases.jsonl.gz"
