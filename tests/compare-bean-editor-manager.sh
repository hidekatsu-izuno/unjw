#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/BeanEditorManagerProbe.java tests/fixtures/editors/ObjectEditor.java
jar cfe "$work/app.jar" BeanEditorManagerProbe -C "$work/classes" .
"${UNJW_REFERENCE_JAVA:-java}" -Djava.awt.headless=true -jar "$work/app.jar" > "$work/ref"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    target/debug/unjw run "$work/app.wasm" > "$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS JavaBeans property editor manager (Java $release)"
done
