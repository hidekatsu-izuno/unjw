#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

compare_probe() {
    local probe=$1 source_release=$2
    local dir="$work/$probe"
    mkdir -p "$dir/classes"
    javac --release "$source_release" -Xlint:-options -d "$dir/classes" "tests/fixtures/$probe.java"
    jar cfe "$dir/probe.jar" "$probe" -C "$dir/classes" .
    "$java" -jar "$dir/probe.jar" >"$dir/expected"
    "$cli" wasm --java-version "$release" "$dir/probe.jar" -o "$dir/probe.wasm"
    mv "$dir/probe.jar" "$dir/original.jar"
    "$cli" run "$dir/probe.wasm" >"$dir/actual"
    diff -u "$dir/expected" "$dir/actual"
    echo "PASS $probe (Java $release)"
}

compare_probe ForkLifecycleProbe 8
if (( release >= 21 )); then
    compare_probe ForkInterruptibleProbe 21
fi
if (( release >= 25 )); then
    compare_probe ForkInterruptibleRunProbe 25
fi
