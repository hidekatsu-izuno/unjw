#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=XmlValidationFileProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
printf '%s' '<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"><xs:element name="s" type="xs:string"/></xs:schema>' >"$work/classes/schema.xsd"
printf '%s' '<s>jar</s>' >"$work/classes/sample.xml"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    ref="$work/ref$release"
    run="$work/run$release"
    for dir in "$ref" "$run"; do
        mkdir -p "$dir"
        cp "$work/classes/schema.xsd" "$dir/text file.xsd"
        printf '%s' '<s>漢字 &amp; é</s>' >"$dir/text file.xml"
        printf '%s' '<s>relative</s>' >"$dir/relative.xml"
    done
    (cd "$ref" && "$java" -jar "$work/app.jar" "$ref") >"$work/expected"
    "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/saved.jar"
    "$cli" run --allow-dir "$run::." --allow-dir "$run::/xml" "$work/app.wasm" -- /xml >"$work/actual"
    mv "$work/saved.jar" "$work/app.jar"
    diff -u "$work/expected" "$work/actual"
    diff -r "$ref" "$run"
    echo "PASS $probe (Java $release)"
done
