#!/usr/bin/env bash
# Reuse the same archive and Wasm to distinguish startup and runtime settings.
set -euo pipefail
cd "$(dirname "$0")/.."
java=${UNJW_REFERENCE_JAVA:-java}
cli=${UNJW_CLI:-target/debug/unjw}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work/classes" tests/fixtures/SerialFilterSettingsProbe.java
jar cfe "$work/app.jar" SerialFilterSettingsProbe -C "$work/classes" .
"$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"

for mode in absent security security-error override empty separators negative overflow unknown missing; do
    options=()
    args=()
    case "$mode" in
        security) args=('maxarray=3');;
        security-error) args=('maxdepth=bad');;
        override) options=('-Djdk.serialFilter=maxarray=4'); args=('maxarray=-1');;
        empty) options=('-Djdk.serialFilter='); args=('maxarray=1');;
        separators) options=('-Djdk.serialFilter=;;');;
        negative) options=('-Djdk.serialFilter=maxarray=-1');;
        overflow) options=('-Djdk.serialFilter=maxrefs=9223372036854775808');;
        unknown) options=('-Djdk.serialFilter=foo=42');;
        missing) options=('-Djdk.serialFilter=!*;java.base/');;
    esac
    "$java" "${options[@]}" -jar "$work/app.jar" "${args[@]}" >"$work/expected" 2>"$work/log" || { cat "$work/log" >&2; exit 1; }
    "$cli" run --allow-dir "" "${options[@]}" "$work/app.wasm" -- "${args[@]}" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS SerialFilterSettingsProbe ($mode, Java $release)"
done

printf '%s\n' 'jdk.serialFilter=maxarray=7' >"$work/settings"
for mode in file startup; do
    options=()
    if [[ $mode == startup ]]; then options=('-Djdk.serialFilter=maxarray=6'); fi
    "$java" "-Djava.security.properties=$work/settings" "${options[@]}" -jar "$work/app.jar" >"$work/expected"
    "$cli" run --allow-dir "$work::/data" -Djava.security.properties=/data/settings "${options[@]}" "$work/app.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS SerialFilterSettingsProbe ($mode, Java $release)"
done
