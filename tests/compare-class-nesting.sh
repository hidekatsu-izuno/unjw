#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -g -d "$work/classes" tests/fixtures/{ClassNestingProbe,MemberArrayProbe}.java
cp "$work/classes/"'ClassNestingProbe$1Local.class' "$work/classes/local.bin"
cp "$work/classes/"'ClassNestingProbe$1.class' "$work/classes/anonymous.bin"
for main in ClassNestingProbe MemberArrayProbe; do
    jar cfe "$work/app.jar" "$main" -C "$work/classes" .
    "$java" -jar "$work/app.jar" >"$work/ref"
    "$cli" compile --java-version 25 "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "" "$work/app.wasm" >"$work/actual"
    diff -u "$work/ref" "$work/actual"
    echo "PASS $main"
done
