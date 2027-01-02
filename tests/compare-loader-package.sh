#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac -encoding UTF-8 --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/LoaderPackageProbe.java
cd "$work"
mkdir -p deployment/content runtime 'classes/child dir'
printf 'package payload; public class First {}\n' >First.java
printf 'package payload; public class Second {}\n' >Second.java
javac --release 8 -Xlint:-options -d classes First.java
javac --release 8 -Xlint:-options -d deployment/content Second.java
cp -r classes/payload 'classes/child dir/'
printf 'Class-Path: content/\nSealed: true\nImplementation-Title: main\nSpecification-Version: 2.0\n\nName: payload/\nImplementation-Title: section\n' >manifest
jar cfem deployment/app.jar LoaderPackageProbe manifest -C classes .
"$java" -jar deployment/app.jar >ref
"$cli" wasm --java-version "$version" deployment/app.jar -o app.wasm
mv deployment saved
"$cli" run --allow-dir runtime::. app.wasm >out || { cat out; exit 1; }
diff -u ref out
echo "PASS LoaderPackageProbe (Java $version)"
