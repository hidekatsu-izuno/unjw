#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 25 -d "$work/classes" tests/fixtures/ResolverBuildProbe.java
jar cfe "$work/app.jar" ResolverBuildProbe -C "$work/classes" .
mkdir "$work/ref" "$work/generated"
java -jar "$work/app.jar" "$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "$work/generated::/data" "$work/app.wasm" -- /data
cmp "$work/ref/ResolvedFrames.class" "$work/generated/ResolvedFrames.class"
cmp "$work/ref/ThroughChain.class" "$work/generated/ThroughChain.class"
for variant in inherited override callback; do
    cmp "$work/ref/ResolvedFrames.class" "$work/ref/$variant.class"
    cmp "$work/ref/$variant.class" "$work/generated/$variant.class"
done
mkdir "$work/run"
cp "$work/generated/"{ResolvedFrames,ThroughChain}.class "$work/run/"
javac --release 25 -cp "$work/run" -d "$work/run" tests/fixtures/RunResolvedFrames.java
java -Xverify:all -cp "$work/run" RunResolvedFrames
jar cfe "$work/run.jar" RunResolvedFrames -C "$work/run" .
"$cli" run --java-version 25 --allow-dir "" "$work/run.jar"
echo "PASS ResolverBuildProbe (Java 25)"
