#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -d "$work/classes" tests/fixtures/UnixDomainSocketAddressProbe.java
jar cfe "$work/app.jar" UnixDomainSocketAddressProbe -C "$work/classes" .
java -jar "$work/app.jar" </dev/null >"$work/expected"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run "$work/app.wasm" </dev/null >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS UnixDomainSocketAddressProbe"
