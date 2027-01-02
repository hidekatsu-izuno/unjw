#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=MultiResolutionImageProbe
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ { print $3 }')
javac --release 11 -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/probe.jar" "$probe" -C "$work/classes" .
"$java" -Djava.awt.headless=true -jar "$work/probe.jar" >"$work/ref"
"$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
"$cli" run --allow-dir "" "$work/probe.wasm" >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS $probe (Java $release)"
