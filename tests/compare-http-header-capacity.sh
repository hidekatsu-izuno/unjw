#!/usr/bin/env bash
# Transport-specific regression test. No network access or external peer.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/HttpHeaderCapacityProbe.java
jar cfe "$work/test.jar" HttpHeaderCapacityProbe -C "$work/classes" .
"${UNJW_CLI:-target/debug/unjw}" run --java-version 25 "$work/test.jar" >"$work/out"
echo 'capacity failure recovered' | diff -u - "$work/out"
echo 'PASS HttpHeaderCapacityProbe'
