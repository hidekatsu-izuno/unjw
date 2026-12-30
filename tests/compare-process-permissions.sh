#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 11 -d "$work" tests/fixtures/ProcessPermissions.java
jar cfe "$work/app.jar" ProcessPermissions -C "$work" ProcessPermissions.class
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
program=$(type -P true)
check() {
    local expected=$1
    shift
    "$cli" run "$work/app.wasm" "$@" -- true "$program" test-alias > "$work/out"
    diff -u <(printf '%s\n' $expected) "$work/out"
}
check '0 0 denied'
check 'denied denied denied' --allow-process ""
check 'denied denied 0' --allow-process "test-alias=$program"
check 'denied denied denied' --allow-process "test-alias=$program" --allow-process ""
check '0 denied denied' --allow-process "" --allow-process "true=$program"
echo 'PASS process permissions'
