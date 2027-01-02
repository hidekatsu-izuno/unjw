#!/usr/bin/env bash
# Use javac from PATH and optionally select a separate reference VM.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
reference_java=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference_java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/BeanImageProbe.java
icons="$work/classes/icons"
echo 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=' | base64 -d >"$icons/icon.png"
echo 'R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAkQBADs=' | base64 -d >"$icons/icon.gif"
echo text >"$icons/text.txt"
jar cfe "$work/app.jar" icons.BeanImageProbe -C "$work/classes" .
"$reference_java" -Djava.awt.headless=true -jar "$work/app.jar" >"$work/expected"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/hidden.jar"
"$cli" run "$work/app.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS BeanImageProbe Java $version"
