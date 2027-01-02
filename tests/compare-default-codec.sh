#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export LC_ALL=C.UTF-8
cli=target/debug/unjw
javac --release 8 -encoding UTF-8 -Xlint:-options -d "$work/classes" tests/fixtures/DefaultCodecProbe.java
jar cfe "$work/app.jar" DefaultCodecProbe -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    for charset in ISO-8859-1 US-ASCII UTF-16LE UTF-8; do
        dir="$work/$version-$charset"
        mkdir -p "$dir/ref" "$dir/out"
        (cd "$dir/ref" && "$java" "-Dfile.encoding=$charset" -jar "$work/app.jar") >"$dir/reference"
        "$cli" run "-Dfile.encoding=$charset" --allow-dir "$dir/out::." "$work/app.wasm" >"$dir/actual"
        diff -u "$dir/reference" "$dir/actual"
        cmp "$dir/ref/nio.txt" "$dir/out/nio.txt"
        cmp "$dir/ref/default.txt" "$dir/out/default.txt"
        echo "PASS default codec ($charset, Java $version)"
    done
done
