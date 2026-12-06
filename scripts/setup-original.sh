#!/usr/bin/env bash
# Builds the validator.js side the cases were recorded from: validator.js at tag 13.15.35 with
# original/adapter.js as src/verify/adapter.js, its tests routed through the adapter, and the
# napi bridge (bridge/) at rust/validator. Needs git, Node 20+ and npm.
# Usage: scripts/setup-original.sh [folder]   (default: target/original/validator.js)
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
dest="${1:-$here/target/original/validator.js}"
tag="13.15.35"
commit="7a8079709cd4cb27b2a1846e6f6508d68c9d928f"

if [ ! -d "$dest/.git" ]; then
  mkdir -p "$(dirname "$dest")"
  git -c advice.detachedHead=false clone --quiet --branch "$tag" --depth 1 \
    https://github.com/validatorjs/validator.js "$dest"
fi
cd "$dest"
test "$(git rev-parse HEAD)" = "$commit" || { echo "expected $commit at $tag" >&2; exit 1; }
git checkout --quiet -- test
npm install --ignore-scripts --no-audit --no-fund --legacy-peer-deps --silent
npx babel src -d . --quiet
mkdir -p src/verify build
cp "$here/original/adapter.js" src/verify/adapter.js
cp "$here/original/rust-glue.js" test/rust-glue.js
git apply "$here/original/tests-through-adapter.patch"
npx --yes esbuild@0.25.0 src/index.js --bundle --format=iife --global-name=validator \
  --footer:js='validator = validator.default; if (typeof module !== "undefined") module.exports = validator;' \
  --outfile=validator.js --log-level=warning
npx --yes esbuild@0.25.0 src/verify/adapter.js --bundle --format=esm --platform=node \
  --outfile=build/adapter.mjs --log-level=warning

mkdir -p rust
rm -rf rust/validator
cp -R "$here/bridge" rust/validator
sed -i.bak "s#^validatorjs-verify = { path = .* }#validatorjs-verify = { path = \"$here/verify\" }#" rust/validator/Cargo.toml
rm rust/validator/Cargo.toml.bak
gunzip -c "$here/cases/cases.jsonl.gz" > rust/validator/cases.jsonl
gunzip -c "$here/cases/inputs.jsonl.gz" > rust/validator/inputs.jsonl
echo "validator.js $tag ready at $dest"
