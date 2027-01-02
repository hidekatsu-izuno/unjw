#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export TZ=UTC
probe=ZipTimesProbe
release=8
if [[ ${1:-} == --local ]]; then
    (( version >= 11 )) || { echo "Local ZIP times require Java 11 or later" >&2; exit 1; }
    probe=ZipLocalTimeProbe
    release=11
fi
javac --release "$release" -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
mkdir "$work/data"
"$java" -jar "$work/app.jar" "$work/data/ref.zip" >"$work/ref"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "$work/data::/data" "$work/app.wasm" -- /data/out.zip >"$work/out"
diff -u "$work/ref" "$work/out"
"$java" -jar "$work/app.jar" "$work/data/out.zip" read >"$work/from-wasm"
"$cli" run --allow-dir "$work/data::/data" "$work/app.wasm" -- /data/ref.zip read >"$work/from-java"
"$java" -jar "$work/app.jar" "$work/data/ref.zip" read >"$work/reference-read"
diff -u "$work/reference-read" "$work/from-java"
diff -u "$work/reference-read" "$work/from-wasm"
echo "PASS $probe (Java $version)"
