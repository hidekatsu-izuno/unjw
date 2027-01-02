#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/BeanXml{Writer,Reader}Probe.java
java -Djava.awt.headless=true -cp "$work/classes" BeanXmlWriterProbe > "$work/classes/graph.xml"
jar cfe "$work/app.jar" BeanXmlReaderProbe -C "$work/classes" .
java -Djava.awt.headless=true -jar "$work/app.jar" > "$work/ref"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out" || { cat "$work/out"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS OpenJDK graph read by XMLDecoder (Java $release)"
done
