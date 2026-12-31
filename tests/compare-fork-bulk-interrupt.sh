#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=tests/fixtures/ForkBulkInterruptProbe.java
if (( release <= 21 )); then
    # Earlier ForkJoinPool.invokeAll used the uninterruptible algorithm.
    sed 's/invokeAllUninterruptibly/invokeAll/g' "$probe" > "$work/ForkBulkInterruptProbe.java"
    probe="$work/ForkBulkInterruptProbe.java"
fi
javac --release "$release" -Xlint:-options -d "$work/classes" "$probe"
jar cfe "$work/probe.jar" ForkBulkInterruptProbe -C "$work/classes" .
"$java" -jar "$work/probe.jar" >"$work/expected"
"$cli" compile --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
mv "$work/probe.jar" "$work/original.jar"
"$cli" run "$work/probe.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS ForkBulkInterruptProbe (Java $release)"
