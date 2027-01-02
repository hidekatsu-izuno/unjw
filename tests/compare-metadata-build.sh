#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 25 -d "$work/classes" tests/fixtures/MetadataBuildProbe.java
jar cfe "$work/app.jar" MetadataBuildProbe -C "$work/classes" .
mkdir "$work/ref" "$work/generated"
java -jar "$work/app.jar" "$work/ref" >"$work/expected"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "$work/generated::/data" "$work/app.wasm" -- /data >"$work/actual"
diff -u "$work/expected" "$work/actual"
for name in Generated.class anonymous.bin copy.bin init.bin Tuple.class tuple-copy.bin empty.bin; do
    cmp "$work/ref/$name" "$work/generated/$name"
done
java -Xverify:all -cp "$work/generated" Generated
java -Xverify:all -cp "$work/generated" Tuple
echo "PASS MetadataBuildProbe (Java 25)"
