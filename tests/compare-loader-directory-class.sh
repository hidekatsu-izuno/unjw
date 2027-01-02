#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac -encoding UTF-8 --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/LoaderDirectoryClassProbe.java
cd "$work"
mkdir -p deployment/content runtime
printf A >deployment/content/anchor.txt
printf "package payload; public class Message { static { System.out.println(answer()); } static int answer() { return 42; } }\n" >Message.java
javac --release 8 -Xlint:-options -d deployment/content Message.java
mkdir -p 'deployment/content/child dir'
cp -r deployment/content/payload 'deployment/content/child dir/'
printf 'Class-Path: content/\n' >manifest
jar cfem deployment/app.jar LoaderDirectoryClassProbe manifest -C classes .
"$java" -jar deployment/app.jar >ref
"$cli" wasm --java-version "$version" deployment/app.jar -o app.wasm
mv deployment saved
"$cli" run --allow-dir runtime::. app.wasm >out || { cat out; exit 1; }
diff -u ref out
echo "PASS LoaderDirectoryClassProbe (Java $version)"
