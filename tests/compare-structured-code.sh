#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 25 -d "$work/probe" tests/fixtures/StructuredCodeProbe.java
jar cfe "$work/probe.jar" StructuredCodeProbe -C "$work/probe" .
java -jar "$work/probe.jar" >"$work/ref"
"$cli" run --java-version 25 "$work/probe.jar" >"$work/generated"
diff -u <(tail -n +2 "$work/ref") <(tail -n +2 "$work/generated")
for source in ref generated; do
    mkdir "$work/$source-classes"
    python3 - "$work/$source" "$work/$source-classes/StructuredMath.class" <<'PY'
import json, pathlib, sys
with open(sys.argv[1]) as data:
    pathlib.Path(sys.argv[2]).write_bytes(bytes(b & 255 for b in json.loads(data.readline())))
PY
    javac --release 25 -cp "$work/$source-classes" -d "$work/$source-classes" tests/fixtures/RunStructured.java
    jar cfe "$work/$source.jar" RunStructured -C "$work/$source-classes" .
    java -Xverify:all -jar "$work/$source.jar" >"$work/$source.out"
done
diff -u "$work/ref.out" "$work/generated.out"
"$cli" wasm --java-version 25 "$work/generated.jar" -o "$work/generated.wasm"
"$cli" run "$work/generated.wasm" >"$work/actual"
diff -u "$work/ref.out" "$work/actual"
echo "PASS StructuredCodeProbe and RunStructured (Java 25)"
