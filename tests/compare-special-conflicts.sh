#!/usr/bin/env bash
# Simulate an incompatible interface update without recompiling implementors.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/classes"
javac --release 17 -d "$classes" tests/fixtures/DefinedConflictProbe.java
javac --release 17 -d "$classes" tests/fixtures/special-change/SecondDefault.java
jar cfe "$work/linked.jar" LinkedConflictProbe -C "$classes" .

# Link the same hierarchy at run time through Lookup.defineClass.
mv "$classes/LinkedConflictProbe.class" "$work/"
for type in FirstDefault SecondDefault CombinedDefault ReversedDefault ConflictBody PlainBody; do
    mv "$classes/$type.class" "$classes/$type.bin"
done
jar cfe "$work/defined.jar" DefinedConflictProbe -C "$classes" .

if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { print $3 }')
    for mode in linked defined; do
        "$java" -jar "$work/$mode.jar" >"$work/reference"
        "$cli" wasm --java-version "$version" "$work/$mode.jar" -o "$work/app.wasm"
        "$cli" run "$work/app.wasm" >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        echo "PASS $mode default conflicts (Java $version)"
    done
done
