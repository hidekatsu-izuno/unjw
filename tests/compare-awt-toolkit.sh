#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
probe=AwtToolkitProbe
mkdir "$work/data"
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/$probe.jar" "$probe" -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    (cd "$work/data" && "$java" -Djava.awt.headless=true -jar "$work/$probe.jar") >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
    runner=$(realpath "$cli")
    (cd "$work/data" && "$runner" run --allow-dir "$work/data::." "$work/$probe.wasm") >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $version)"
    if (( version >= 17 )); then
        props=AwtDesktopPropertiesProbe
        if [[ ! -f "$work/$props.jar" ]]; then
            javac --release 17 -d "$work/props" "tests/fixtures/$props.java"
            jar cfe "$work/$props.jar" "$props" -C "$work/props" .
        fi
        "$java" -Djava.awt.headless=true -jar "$work/$props.jar" >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/$props.jar" -o "$work/$props.wasm"
        "$cli" run "$work/$props.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $props (Java $version)"
    fi
done
