#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 25 -d "$work/classes" tests/fixtures/FrameLocalsProbe.java
jar cfe "$work/app.jar" FrameLocalsProbe -C "$work/classes" .
mkdir "$work/ref" "$work/generated"
java -jar "$work/app.jar" "$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "$work/generated::/data" "$work/app.wasm" -- /data
cmp "$work/ref/FrameLocals.class" "$work/generated/FrameLocals.class"
cp "$work/classes"/Frame{State,Parent,Left,Right}.class "$work/generated/"
javac --release 25 -cp "$work/generated" -d "$work/generated" tests/fixtures/RunFrameLocals.java
java -Xverify:all -cp "$work/generated" RunFrameLocals
jar cfe "$work/run.jar" RunFrameLocals -C "$work/generated" .
"$cli" run --java-version 25 --allow-dir "" "$work/run.jar"
echo "PASS FrameLocalsProbe (Java 25)"
