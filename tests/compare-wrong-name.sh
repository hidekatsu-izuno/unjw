#!/usr/bin/env bash
# The path exists, but this_class declares a different binary name.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/WrongNameProbe.java
cp "$work/classes/mismatch/Actual.class" "$work/classes/mismatch/Expected.class"
for main in WrongNameProbe Expected Child; do
    jar cfe "$work/app.jar" "mismatch.$main" -C "$work/classes" .
    expected=0
    actual=0
    "$java" -jar "$work/app.jar" mismatch.Child >"$work/jdk.out" 2>"$work/jdk.err" || expected=$?
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" -- mismatch.Child >"$work/wc.out" 2>"$work/wc.err" || actual=$?
    diff -u "$work/jdk.out" "$work/wc.out"
    diff -u "$work/jdk.err" "$work/wc.err"
    [[ $expected == "$actual" ]] || { echo "exit $actual, expected $expected" >&2; exit 1; }
    echo "PASS $main (Java $version)"
done
