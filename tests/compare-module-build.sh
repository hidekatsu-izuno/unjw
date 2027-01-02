#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 25 -d "$work/probe" tests/fixtures/ModuleBuildProbe.java
jar cfe "$work/probe.jar" ModuleBuildProbe -C "$work/probe" .
mkdir -p "$work"/{ref,generated}/demo/{api,impl}
java -jar "$work/probe.jar" "$work/ref" >"$work/expected"
"$cli" wasm --java-version 25 "$work/probe.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "$work/generated::/data" "$work/app.wasm" -- /data >"$work/actual"
diff -u "$work/expected" "$work/actual"
"$cli" run --allow-dir "" "$work/app.wasm" -- "$work/generated" denied >"$work/denied"
grep -qx denied "$work/denied"
test ! -e "$work/generated/denied.class"
for dir in ref generated; do
    java -Xverify:all --module-path "$work/$dir" --module demo.app
done
# --describe-module iterates unordered sets. Compare the actual classfiles.
for file in plain.bin extra.bin module-info.class demo/api/Main.class demo/impl/Helper.class; do
    cmp "$work/ref/$file" "$work/generated/$file"
done
echo "PASS ModuleBuildProbe (Java 25)"
