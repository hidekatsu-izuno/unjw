#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export LC_ALL=C
probe=RandomGeneratorAllProbe
javac --release 17 -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/probe.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    if (( release < 17 )); then
        echo "SKIP RandomGeneratorFactory requires Java 17 or later"
        continue
    fi
    "$java" -jar "$work/probe.jar" >"$work/reference"
    if ! grep -q '^L32X64MixRandom ' "$work/reference"; then
        echo "SKIP Java $release reference runtime lacks the LXM providers"
        continue
    fi
    # Discovery order is unspecified. Compare every entry.
    sort "$work/reference" >"$work/expected"
    "$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
    "$cli" run "$work/probe.wasm" | sort >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $release)"
done
