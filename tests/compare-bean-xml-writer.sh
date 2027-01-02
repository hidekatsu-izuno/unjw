#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/BeanXmlWriterProbe.java
jar cfe "$work/app.jar" BeanXmlWriterProbe -C "$work/classes" .
javac --release 8 -Xlint:-options -cp "$work/classes" -d "$work/classes" tests/fixtures/BeanXmlCheck.java
# Compare the reconstructed graph, allowing different XML indentation and ids.
java -Djava.awt.headless=true -jar "$work/app.jar" > "$work/ref.xml"
java -cp "$work/classes" BeanXmlCheck "$work/ref.xml" > "$work/ref"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out.xml"
    version=$release
    if [[ $release == 8 ]]; then version=1.8; fi
    grep -Fq "<java version=\"$version\"" "$work/out.xml" || { cat "$work/out.xml"; exit 1; }
    java -cp "$work/classes" BeanXmlCheck "$work/out.xml" > "$work/out" || { cat "$work/out.xml"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS XMLEncoder graph read by OpenJDK XMLDecoder (Java $release)"
done
