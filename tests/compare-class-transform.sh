#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 25 -g -d "$work/probe" tests/fixtures/{ClassTransformProbe,TransformInput}.java
mv "$work/probe/TransformInput.class" "$work/probe/input.bin"
jar cfe "$work/probe.jar" ClassTransformProbe -C "$work/probe" .
java -jar "$work/probe.jar" >"$work/ref"
"$cli" run --java-version 25 "$work/probe.jar" >"$work/generated"
diff -u <(head -n -1 "$work/ref") <(head -n -1 "$work/generated")
for source in ref generated; do
    mkdir "$work/$source-classes"
    python3 - "$work/$source" "$work/$source-classes/Transformed.class" <<'PY'
import json, pathlib, sys
data = pathlib.Path(sys.argv[1]).read_text().splitlines()
assert data[:-1] == ["2", "2/2/2", "BA+B+A-A-B", "1", "0"], data[:-1]
pathlib.Path(sys.argv[2]).write_bytes(bytes(b & 255 for b in json.loads(data[-1])))
PY
    javac --release 25 -cp "$work/$source-classes" -d "$work/$source-classes" tests/fixtures/RunTransformed.java
    jar cfe "$work/$source.jar" RunTransformed -C "$work/$source-classes" .
    java -Xverify:all -jar "$work/$source.jar" >"$work/$source.out"
done
diff -u "$work/ref.out" "$work/generated.out"
"$cli" wasm --java-version 25 "$work/generated.jar" -o "$work/generated.wasm"
"$cli" run "$work/generated.wasm" >"$work/actual"
diff -u "$work/ref.out" "$work/actual"
echo "PASS ClassTransformProbe and RunTransformed (Java 25)"
