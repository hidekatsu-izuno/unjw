#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 25 -d "$work/classes" tests/fixtures/CodeTypeBuildProbe.java
jar cfe "$work/app.jar" CodeTypeBuildProbe -C "$work/classes" .
mkdir "$work/ref" "$work/generated" "$work/shifted" "$work/shared"
java -jar "$work/app.jar" "$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "$work/generated::/data" "$work/app.wasm" -- /data
cmp "$work/ref/TypeSites.class" "$work/generated/TypeSites.class"
cmp "$work/ref/shared.class" "$work/generated/shared.class"
cp "$work/generated/shared.class" "$work/shared/TypeSites.class"
cmp "$work/ref/shifted.class" "$work/generated/shifted.class"
cp "$work/generated/shifted.class" "$work/shifted/TypeSites.class"
javac --release 25 -cp "$work/generated" -d "$work/runner" tests/fixtures/RunTypeSites.java
for dir in generated shared shifted; do
    java -Xverify:all -cp "$work/$dir:$work/runner" RunTypeSites
    jar cfe "$work/$dir.jar" RunTypeSites -C "$work/runner" . -C "$work/$dir" TypeSites.class
    "$cli" run --java-version 25 --allow-dir "" "$work/$dir.jar"
done
echo "PASS CodeTypeBuildProbe (Java 25)"
