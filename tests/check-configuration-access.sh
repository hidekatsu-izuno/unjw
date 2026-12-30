#!/usr/bin/env bash
# Trace actual profile opens on Linux, including runs where a linked API is unused.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) != Linux ]]; then echo 'SKIP requires Linux inotify'; exit 0; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work" tests/fixtures/ConfigurationAccessProbe.java
jar cfe "$work/app.jar" ConfigurationAccessProbe -C "$work" ConfigurationAccessProbe.class
cli=target/debug/unjw
options=()
measure=false
before=
case ${1:-} in
    --equivalent) options+=(--equivalent); shift ;;
    --measure) measure=true; shift ;;
    --before) measure=true; before=${2:?provide the trusted CLI built at 38d1aa671}; shift 2 ;;
esac
if (($# == 0)); then set -- 8 11 17 21 25; fi
if "$measure"; then
    python3 -B tests/fixtures/measure_configuration_builds.py "$cli" "$work/app.jar" "$before" "$@"
    exit
fi
for version in "$@"; do
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    python3 tests/fixtures/check_configuration_access.py "$cli" "$work/app.wasm" "$version" "${options[@]}"
done
