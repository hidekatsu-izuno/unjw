#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
compare_wait() {
    local release=$1 main=$2
    javac --release "$release" -Xlint:-options -d "$work" "tests/fixtures/$main.java"
    jar cfe "$work/app.jar" "$main" -C "$work" "$main.class"
    timeout 15s java -jar "$work/app.jar" true > "$work/ref"
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    timeout 180s target/debug/unjw run "$work/app.wasm" --allow-process "cat=$(type -P cat)" -- false > "$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS $main (Java $release)"
}
compare_wait 8 ProcessTimedWaitProbe
compare_wait 25 ProcessDurationWaitProbe
