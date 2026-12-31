#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probes=(OpenJdkXsltIssues XmlStylesheetAccessProbe XmlStylesheetModulesProbe XmlStylesheetDocumentProbe XmlDocumentSetProbe XmlImportProbe XmlLiteralStylesheetProbe XmlTransformAdaptersProbe XmlTransformStaxProbe XmlStylesheetProbe XmlNumberWidthProbe)
mkdir "$work/data"
cat > "$work/data/part.xsl" <<'XML'
<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:template match="i">file</xsl:template>
</xsl:stylesheet>
XML
cat > "$work/data/values.xml" <<'XML'
<rows><i a="1">first</i><i a="2">second</i></rows>
XML
for probe in "${probes[@]}"; do
    target=8
    if [[ $probe == XmlTransformAdaptersProbe ]]; then target=11; fi
    javac --release "$target" -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
done
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    for probe in "${probes[@]}"; do
        if (( release < 11 )) && [[ $probe == XmlTransformAdaptersProbe ]]; then
            echo "SKIP Source.isEmpty requires Java 11 or later"
            continue
        fi
        ref_args=()
        mounts=()
        guest_args=()
        if [[ $probe == XmlStylesheetModulesProbe || $probe == XmlStylesheetDocumentProbe ]]; then
            ref_args=("$work/data")
            mounts=(--allow-dir "$work/data::/xml")
            guest_args=(-- /xml)
        fi
        "$java" -jar "$work/$probe.jar" "${ref_args[@]}" >"$work/expected"
        "$cli" compile --java-version "$release" "$work/$probe.jar" -o "$work/app.wasm"
        "$cli" run "${mounts[@]}" "$work/app.wasm" "${guest_args[@]}" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $release)"
    done
done
