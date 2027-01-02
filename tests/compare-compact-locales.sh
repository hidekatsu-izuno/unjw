#!/usr/bin/env bash
# Run through tools/low-load with a Java 17, 21 or 25 reference VM.
set -euo pipefail
cd "$(dirname "$0")/.."
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mapfile -t tags < <(python3 -c '
import sys, zipfile
v = sys.argv[1]
with zipfile.ZipFile("src/runtime_data/runtime-tables.zip") as zf:
    tags = set()
    for line in zf.read("compact-formats.tsv").decode("utf-8").splitlines():
        parts = line.split("\t", 3)
        if parts[0] == v:
            tags.update(parts[2].split(","))
    for tag in sorted(tags):
        print(tag)
' "$version")
(( ${#tags[@]} > 0 ))
javac --release 17 -d "$work/classes" tests/fixtures/CompactLocaleProbe.java
jar cfe "$work/app.jar" CompactLocaleProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" "${tags[@]}" >"$work/expected"
cli=target/debug/unjw
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
"$cli" run "$work/app.wasm" -- "${tags[@]}" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS CompactLocaleProbe (${#tags[@]} locale tags, Java $version)"
