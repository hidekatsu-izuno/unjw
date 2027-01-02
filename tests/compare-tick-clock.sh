#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
compare() {
    local main=$1 release=$2
    javac --release "$release" -Xlint:-options -d "$work/$main" "tests/fixtures/$main.java"
    jar cfe "$work/app.jar" "$main" -C "$work/$main" .
    "$java" -Dunjw.reference=true -jar "$work/app.jar" >"$work/ref"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/saved.jar"
    "$cli" run "$work/app.wasm" >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS $main (Java $version)"
}
compare TickClockProbe 8
if ((version >= 11)); then compare TickMillisProbe 11; fi
if ((version >= 17)); then compare TickSourceProbe 17; fi
