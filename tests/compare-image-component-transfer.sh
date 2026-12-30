#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
probe=ImageComponentTransferProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    ref="$work/ref-$version"
    runtime="$work/wasm-$version"
    mkdir -p "$ref" "$runtime"
    (cd "$ref"; "$java" -Djava.awt.headless=true -jar "$work/app.jar" reference)
    if [[ ${REFERENCE_ONLY:-0} == 1 ]]; then continue; fi
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "$runtime::." "$work/app.wasm" -- guest
    (cd "$runtime"; "$java" -Djava.awt.headless=true -jar "$work/app.jar" read)
    echo "PASS $probe (Java $version)"
done
