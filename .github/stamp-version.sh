#!/usr/bin/env bash
# Writes the release version into the crates and Dioxus.toml, so the installed app knows which version
# it is (the in-app updater compares it with the newest GitHub release). No argument = leave as is.
set -euo pipefail
V="${1:-}"; V="${V#v}"
[ -z "$V" ] && { echo "No release version given - keeping the version in Cargo.toml"; exit 0; }
[[ "$V" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "::error::version '$V' is not like 1.2.3"; exit 1; }
# awk (not "sed -i"): works the same on Linux, macOS (BSD) and Windows runners.
for f in crates/*/Cargo.toml; do
  awk -v v="$V" '!done && /^version = "/ { print "version = \"" v "\""; done=1; next } { print }' "$f" > "$f.tmp" && mv "$f.tmp" "$f"
done
awk -v v="$V" '/^version = "/ { print "version = \"" v "\""; next } { print }' crates/biodata-app/Dioxus.toml > crates/biodata-app/Dioxus.toml.tmp && mv crates/biodata-app/Dioxus.toml.tmp crates/biodata-app/Dioxus.toml
echo "Stamped version $V"
cargo update --workspace --quiet 2>&1 | tail -2 || true
