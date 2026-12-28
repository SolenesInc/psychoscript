#!/usr/bin/env bash
# Re-makes rust/vendor/regress: regress exactly as published on crates.io at <version>, plus
# rust/vendor/regress.patch, which lets a caller limit the steps of a match. Fails if the patch no longer applies, or
# if regress's own tests fail. Temporary: once a regress release can do that, delete rust/vendor/regress, the patch,
# this script and the `exclude` in rust/Cargo.toml, and take regress from crates.io again.
#
# The crates depend on it by path and not by `[patch.crates-io]`, because a patch does not reach a program that
# depends on psychoscript from git.
# Usage: rust/scripts/vendor-regress.sh <version>   (the version rust/Cargo.lock has, e.g. 0.12.0)
set -euo pipefail
cd "$(dirname "$0")/.."
version="${1:?usage: rust/scripts/vendor-regress.sh <version>}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "https://static.crates.io/crates/regress/regress-$version.crate" -o "$tmp/crate.tar.gz"
tar -xzf "$tmp/crate.tar.gz" -C "$tmp"
# `git apply` outside a repository applies exactly or not at all.
(cd "$tmp/regress-$version" && git apply --whitespace=nowarn "$OLDPWD/vendor/regress.patch")
rm -rf vendor/regress
mv "$tmp/regress-$version" vendor/regress
echo "rust/vendor/regress: regress $version + rust/vendor/regress.patch"
cargo test --manifest-path vendor/regress/Cargo.toml --no-default-features --features std,utf16 --target-dir target
