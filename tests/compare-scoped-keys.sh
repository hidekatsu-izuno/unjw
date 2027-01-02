#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -d "$work/classes" tests/fixtures/ScopedValue{Keys,Init}Probe.java
jar cfe "$work/app.jar" ScopedValueKeysProbe -C "$work/classes" .
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
for size in default 2 4 8 16 3 17; do
    flags=()
    if [[ $size != default ]]; then flags+=("-Djava.lang.ScopedValue.cacheSize=$size"); fi
    "$java" "${flags[@]}" -jar "$work/app.jar" >"$work/ref" 2>"$work/ref.err"
    "$cli" run "${flags[@]}" "$work/app.wasm" >"$work/out" 2>"$work/out.err"
    diff -u "$work/ref.err" "$work/out.err"
    diff -u "$work/ref" "$work/out"
    grep -qx 'outer 900' "$work/ref"
    grep -qx 'unbound true true' "$work/ref"
    echo "PASS ScopedValueKeysProbe (Java 25, cacheSize=$size)"
done

jar cfe "$work/init.jar" ScopedValueInitProbe -C "$work/classes" .
"$cli" wasm --java-version 25 "$work/init.jar" -o "$work/init.wasm"
for size in bad 2147483648 ""; do
    flag="-Djava.lang.ScopedValue.cacheSize=$size"
    "$java" "$flag" -jar "$work/init.jar" >"$work/ref" 2>"$work/ref.err"
    "$cli" run "$flag" "$work/init.wasm" >"$work/out" 2>"$work/out.err"
    diff -u "$work/ref.err" "$work/out.err"
    diff -u "$work/ref" "$work/out"
    grep -qx 'java.lang.ExceptionInInitializerError / null' "$work/ref"
    test "$(grep -c '^java.lang.NoClassDefFoundError /' "$work/ref")" -eq 2
    echo "PASS ScopedValueInitProbe (Java 25, cacheSize='$size')"
done
