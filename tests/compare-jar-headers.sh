#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
mkdir -p "$work/classes/data" "$work/mount"
printf abc >"$work/classes/data/message.txt"
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/JarHeaderProbe.java
jar cf "$work/mount/other.jar" -C "$work/classes" data
cp "$work/mount/other.jar" "$work/mount/epoch.jar"
touch -d @0 "$work/mount/epoch.jar"
touch -d @1700000000.654 "$work/mount/other.jar"
printf shared >"$work/shared.txt"
jar cf "$work/first.jar" -C "$work" shared.txt
cp "$work/first.jar" "$work/second.jar"
touch -d @1000000000.123 "$work/first.jar"
touch -d @1600000000.987 "$work/second.jar"
printf 'Main-Class: JarHeaderProbe\nClass-Path: first.jar second.jar\n' >"$work/manifest"
args=("file:$work/mount/other.jar" "file:$work/mount/epoch.jar")
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    jar cfm "$work/app.jar" "$work/manifest" -C "$work/classes" .
    touch -d @1500000000.456 "$work/app.jar"
    "$java" -jar "$work/app.jar" "${args[@]}" >"$work/ref"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mkdir "$work/hidden"
    mv "$work/"*.jar "$work/hidden/"
    "$cli" run --allow-dir "$work/mount" "$work/app.wasm" -- "${args[@]}" >"$work/out"
    mv "$work/hidden/"*.jar "$work/"
    rmdir "$work/hidden"
    diff -u "$work/ref" "$work/out"
    echo "PASS JarHeaderProbe (Java $version)"
done
