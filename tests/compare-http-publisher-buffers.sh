#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/data"
python3 -c 'import sys; sys.stdout.buffer.write((bytes(range(256)) * 157)[:40003])' >"$work/data/body"
javac --release 11 -d "$work/classes" tests/fixtures/HttpPublisherBuffersProbe.java
jar cfe "$work/app.jar" HttpPublisherBuffersProbe -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
for value in 0x2000 32768 invalid; do
    "$java" "-Djdk.httpclient.bufsize=$value" -jar "$work/app.jar" "$work/data/body" >"$work/ref"
    "$cli" run --allow-dir "$work/data::/data" "-Djdk.httpclient.bufsize=$value" "$work/app.wasm" -- /data/body >"$work/out"
    diff -u "$work/ref" "$work/out"
done
for first in client empty; do
    "$java" -jar "$work/app.jar" "$work/data/body" "$first" >"$work/ref"
    "$cli" run "$work/app.wasm" -- /data/body "$first" >"$work/out"
    diff -u "$work/ref" "$work/out"
done
echo "PASS HttpPublisherBuffersProbe (Java $version)"
