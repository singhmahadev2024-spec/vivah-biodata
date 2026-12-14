#!/usr/bin/env bash
# Writes the release version into the crates and Dioxus.toml, so the installed app knows which version
# it is (the in-app updater compares it with the newest GitHub release). No argument = leave as is.
set -euo pipefail
V="${1:-}"; V="${V#v}"
[ -z "$V" ] && { echo "No release version given - keeping the version in Cargo.toml"; exit 0; }
[[ "$V" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "::error::version '$V' is not like 1.2.3"; exit 1; }
for f in crates/*/Cargo.toml; do sed -i "0,/^version = \".*\"/s//version = \"$V\"/" "$f"; done
sed -i "s/^version = \".*\"/version = \"$V\"/" crates/biodata-app/Dioxus.toml
echo "Stamped version $V"
cargo update --workspace --quiet 2>&1 | tail -2 || true
