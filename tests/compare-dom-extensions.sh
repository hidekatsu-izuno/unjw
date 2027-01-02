#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source tests/xsd-reference.sh
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for probe in XmlCharsetMappingProbe DomSchemaEncodingProbe DomSchemaEndProbe DomSchemaLocationProbe DomEntityLocationProbe DomSchemaErrorsProbe DomSchemaPrefixProbe DomSchemaQNameProbe DomQNameEnumerationProbe DomSchemaContentProbe DomSchemaOverrideProbe DomSchemaListProbe DomSchemaTypesProbe DomSchemaProbe DomGeneralEntityProbe DomNestedDtdProbe DomDtdSectionsProbe DomExternalDtdProbe DomCopyAdoptProbe DomCopyWriteProbe DomCopyMutationProbe DomCopyHandlerProbe DomAttributeEntityProbe DomAttributeTypeProbe DomStreamingProbe DomHandlerProbe DomFilterErrorProbe DomFilterProbe DomAttributeEventProbe DomDocumentEditProbe DomAdoptEventProbe DomRangeNodeProbe DomRangeBoundaryProbe DomRangeMutationProbe DomNormalizeMutationProbe DomChildMutationProbe DomMutationProbe DomIteratorProbe DomExtensionsProbe DomServicesProbe; do
    javac --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
    for java in "$@"; do
        version=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
        reference=$(xsd_reference_java "$probe" "$version" "$java" "$@")
        "$reference" -jar "$work/$probe.jar" >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
        "$cli" run "$work/$probe.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
    done
done
