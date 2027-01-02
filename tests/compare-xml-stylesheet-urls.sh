#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=XmlStylesheetUrlProbe
mkdir -p "$work/data/lib"
cat > "$work/data/lib/part.xsl" <<'XML'
<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:template name="part">loaded:<xsl:value-of select="document('values.xml')/v"/></xsl:template>
</xsl:stylesheet>
XML
echo '<v>main</v>' > "$work/data/values.xml"
echo '<v>lib</v>' > "$work/data/lib/values.xml"
jar cf "$work/lib.jar" -C "$work/data" .
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    for prefix in 'jar:file:DIR/lib.jar!' 'file:DIR/data'; do
        "$java" -jar "$work/app.jar" "${prefix/DIR/$work}/main.xsl" file >"$work/expected"
        "$cli" run --allow-dir "$work::/xml" "$work/app.wasm" -- "${prefix/DIR//xml}/main.xsl" file >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe ($prefix Java $release)"
    done
    if [[ ${XSLT_HTTP:-0} == 1 ]]; then
        python3 tests/fixtures/compare_xml_stylesheet_http.py "$java" "$cli" "$work"
    fi
done
