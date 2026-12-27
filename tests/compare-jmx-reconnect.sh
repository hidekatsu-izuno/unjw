#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -d "$work/classes" tests/fixtures/{JmxReconnectProbe,JmxClientNotificationsProbe,JmxRmiServerProbe}.java
jar cfe "$work/app.jar" JmxReconnectProbe -C "$work/classes" .
"${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" >"$work/expected"
"${UNJW_CLI:-target/debug/unjw}" run --java-version 25 "$work/app.jar" -- --check-policy >"$work/actual" || {
    diff -u "$work/expected" "$work/actual" || true
    exit 1
}
diff -u "$work/expected" "$work/actual"
echo 'PASS JmxReconnectProbe (Java 25)'
