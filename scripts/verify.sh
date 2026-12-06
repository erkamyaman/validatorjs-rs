#!/usr/bin/env bash
# Replays every recorded validator.js case against the Rust crate through rust-anything, then runs
# its gate. Needs rust-anything 5.1.1 (`npm i -g rust-anything@5.1.1` or
# `brew install erkamyaman/tap/rust-anything`), Node 20+ and a Rust toolchain.
# Usage: scripts/verify.sh [folder]   (the folder setup-original.sh used)
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
dest="${1:-$here/target/original/validator.js}"
"$here/scripts/setup-original.sh" "$dest"
cd "$dest"
rust-anything build rust/validator
rust-anything diff rust/validator
rust-anything gate rust/validator --accept-known-diffs 25
