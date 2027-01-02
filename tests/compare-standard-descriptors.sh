#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/StandardDescriptorsProbe.java
jar cfe "$work/app.jar" StandardDescriptorsProbe -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
input() {
    if [[ $1 == bulk ]]; then
        python3 -c 'import sys; sys.stdout.buffer.write((bytes(range(256)) * 79)[:20003])'
    else
        printf '\377\000\376ABZ'
    fi
}
for mode in descriptors console bulk; do
    args=()
    if [[ $mode != descriptors ]]; then args+=("$mode"); fi
    input "$mode" | "$java" -jar "$work/app.jar" "${args[@]}" >"$work/ref.out" 2>"$work/ref.err" || {
        cat "$work/ref.err" >&2
        exit 1
    }
    input "$mode" | "$cli" run "$work/app.wasm" -- "${args[@]}" >"$work/actual.out" 2>"$work/actual.err" || {
        cat "$work/actual.err" >&2
        exit 1
    }
    cmp "$work/ref.out" "$work/actual.out"
    cmp "$work/ref.err" "$work/actual.err"
    echo "PASS StandardDescriptorsProbe (Java $version, $mode)"
done
