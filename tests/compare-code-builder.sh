#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 25 -d "$work/probe" tests/fixtures/CodeBuildProbe.java
jar cfe "$work/probe.jar" CodeBuildProbe -C "$work/probe" .
java -jar "$work/probe.jar" >"$work/ref"
"$cli" run --java-version 25 "$work/probe.jar" >"$work/generated"
tail -n +2 "$work/ref" >"$work/ref.methods"
tail -n +2 "$work/generated" >"$work/generated.methods"
diff -u "$work/ref.methods" "$work/generated.methods"

# Pass the guest's actual class bytes through both VMs' loaders and verifiers.
mkdir "$work/app"
python3 - "$work/ref" "$work/generated" "$work/app/GeneratedMath.class" <<'PY'
import json, pathlib, sys
def read(name):
    with open(name) as f:
        return bytes(b & 255 for b in json.loads(f.readline()))
expected, actual = map(read, sys.argv[1:3])
if expected != actual:
    i = next((i for i, (x, y) in enumerate(zip(expected, actual)) if x != y),
             min(len(expected), len(actual)))
    raise SystemExit(f"Class byte mismatch at {i}: {expected[i:i+24]!r} != {actual[i:i+24]!r}")
pathlib.Path(sys.argv[3]).write_bytes(actual)
PY
echo "PASS CodeBuildProbe"
javac --release 25 -cp "$work/app" -d "$work/app" tests/fixtures/RunGenerated.java
jar cfe "$work/app.jar" RunGenerated -C "$work/app" .
java -Xverify:all -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run "$work/app.wasm" >"$work/result"
diff -u "$work/ref" "$work/result"
echo "PASS RunGenerated"
