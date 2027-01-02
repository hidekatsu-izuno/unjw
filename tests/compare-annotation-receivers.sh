#!/usr/bin/env bash
# Compare reflection on VM-created annotations and on application implementations.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then
    set -- MetaAnnotationProbe AnnotationReceiverProbe 'AnnotationReceiverProbe$ViaProxy'
fi
for probe in "$@"; do
    source_name=${probe%%\$*}
    javac --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$source_name.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    "$java" -jar "$work/app.jar" >"$work/ref"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/$probe.jar"
    "$cli" run "$work/app.wasm" >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS $probe (Java $version, $(wc -c <"$work/app.wasm") bytes)"
done
