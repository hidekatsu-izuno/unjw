#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
probe=IccSerialProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/$probe.jar" "$probe" -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
    reference=("$java" -Djava.awt.headless=true -jar "$work/$probe.jar")
    guest=("$cli" run --allow-dir "$work::/data" "$work/$probe.wasm" --)
    "${reference[@]}" write "$work/jdk.bin"
    "${guest[@]}" write /data/guest.bin
    "${reference[@]}" read "$work/guest.bin" >"$work/expected"
    "${guest[@]}" read /data/jdk.bin >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $version)"
done
