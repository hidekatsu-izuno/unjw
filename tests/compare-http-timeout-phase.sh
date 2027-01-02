#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work" tests/fixtures/HttpTimeoutPhaseProbe.java
jar cfe "$work/app.jar" HttpTimeoutPhaseProbe -C "$work" HttpTimeoutPhaseProbe.class
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
python3 tests/fixtures/http_timeout_phase.py "$reference" -jar "$work/app.jar" >"$work/reference"
python3 tests/fixtures/http_timeout_phase.py "$cli" run "$work/app.wasm" -- >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS HttpTimeoutPhaseProbe (Java $version)"
