#!/usr/bin/env bash
# No system keytabs. Both processes use a private guest home and config.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
probe=KerberosKeyTabProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    for mode in home config weak hole; do
        ref="$work/ref-$version-$mode"
        guest="$work/guest-$version-$mode"
        mkdir "$ref" "$guest"
        reference=$java
        if [[ $mode == hole && $version == 8 ]]; then
            reference=$(dirname "$(command -v javac)")/java
        fi
        (cd "$ref"; "$reference" -jar "$work/app.jar" "$mode") >"$work/expected"
        "$cli" run --allow-dir "$guest::." "$work/app.wasm" -- "$mode" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version, $mode)"
    done
    # unjw discards the old snapshot on corruption, even after a valid read.
    mkdir "$work/update-$version"
    "$cli" run --allow-dir "$work/update-$version::." "$work/app.wasm" -- replace >"$work/actual"
    grep -Fxq fresh "$work/actual"
    echo "PASS $probe (Java $version, replace)"
done
