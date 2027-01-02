#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
mkdir -p "$work/classes"
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/LauncherPropertiesProbe.java
jar="$work/test file.jar"
wasm="$work/renamed app.wasm"
jar cfe "$jar" LauncherPropertiesProbe -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$version" "$jar" -o "$wasm"
    for mode in default override; do
        options=()
        args=()
        if [[ $mode == override ]]; then
            options=(-Djava.class.path=bad -Dsun.java.command=bad -Dsun.java.launcher=bad)
            args=(a '' 'x y' 日本)
        fi
        EXPECTED_PATH="$jar" "$java" "${options[@]}" -jar "$jar" "${args[@]}" >"$work/ref"
        "$cli" run --java-version "$version" --allow-env "EXPECTED_PATH=$jar" "${options[@]}" "$jar" -- "${args[@]}" >"$work/direct"
        diff -u "$work/ref" "$work/direct"
        "$cli" run --allow-env "EXPECTED_PATH=$wasm" "${options[@]}" "$wasm" -- "${args[@]}" >"$work/out"
        diff -u "$work/ref" "$work/out"
        echo "PASS launcher properties ($mode, Java $version)"
    done
done
