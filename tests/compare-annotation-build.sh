#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 25 -d "$work/classes" tests/fixtures/AnnotationBuildProbe.java tests/fixtures/CheckAnnotationBuild.java tests/fixtures/TypeAnnotationProbe.java
cp "$work/classes/"'AnnotationBuildProbe$Sample.class' "$work/classes/sample.bin"
cp "$work/classes/"'TypeAnnotationProbe$Sample.class' "$work/classes/types.bin"
jar cfe "$work/app.jar" AnnotationBuildProbe -C "$work/classes" .
mkdir "$work/ref" "$work/generated"
java -jar "$work/app.jar" "$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "$work/generated::/data" "$work/app.wasm" -- /data
for name in Marked Defaults Typed; do
    cmp "$work/ref/$name.class" "$work/generated/$name.class"
done
java -Xverify:all -cp "$work/generated:$work/classes" CheckAnnotationBuild
echo "PASS AnnotationBuildProbe (Java 25)"
