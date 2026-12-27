#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/data"
echo '<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"><xs:element name="n" type="xs:integer"/></xs:schema>' >"$work/data/child.xsd"
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/XmlValidatorResetProbe.java
jar cfe "$work/app.jar" XmlValidatorResetProbe -C "$work/classes" .
if (($# == 0)); then set -- java; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -jar "$work/app.jar" "file:$work/data/" >"$work/ref"
    "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "$work/data::/data" --allow-outgoing "" "$work/app.wasm" -- file:/data/ >"$work/actual"
    # Validator.reset restores the original settings even when OpenJDK
    # loses the security manager before the first StreamSource validation.
    sed '/^reset-/d' "$work/ref" >"$work/expected"
    cat >>"$work/expected" <<'EXPECTED'
reset-default accepted
reset-denied rejected
reset-secure accepted
reset-snapshot accepted
EXPECTED
    diff -u "$work/expected" "$work/actual"
    # Even restored file access cannot read outside the guest mount.
    "$cli" run --allow-outgoing "" "$work/app.wasm" -- file:/data/ >"$work/restricted"
    sed 's/ accepted$/ rejected/' "$work/expected" >"$work/denied"
    diff -u "$work/denied" "$work/restricted"
    echo "PASS XmlValidatorResetProbe access settings (Java $release)"
done
