#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source tests/xsd-reference.sh
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for probe in XmlValidationProbe XmlValidationDomProbe XmlValidationSaxProbe XmlValidationReaderProbe XmlValidationEntityProbe XmlValidationLocationProbe XmlValidationStaxProbe XmlValidationResolverProbe XmlValidationRedefineProbe XmlValidationHttpResultProbe XmlValidationDynamicProbe XmlValidationChildProbe XmlValidationReuseProbe XmlValidationSettingsProbe XmlValidationHandlerProbe XmlValidationEventsProbe XmlValidationSequenceProbe XmlValidationAllProbe XmlValidationContentProbe XmlValidationBaseProbe XmlValidationNilProbe XmlValidationProviderProbe; do
    sources=("tests/fixtures/$probe.java")
    if [[ $probe == XmlValidationStaxProbe ]]; then
        sources+=(tests/fixtures/XmlTransformStaxProbe.java)
    fi
    javac --release 8 -Xlint:-options -d "$work/$probe" "${sources[@]}"
    jar cfe "$work/probe.jar" "$probe" -C "$work/$probe" .
    for java in "$@"; do
        release=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
        reference=$(xsd_reference_java "$probe" "$release" "$java" "$@")
        "$reference" -jar "$work/probe.jar" >"$work/expected"
        # OpenJDK 8 retains the changed secure-processing flag after reset.
        if [[ $probe == XmlValidationSettingsProbe && $release == 8 ]]; then
            sed 's/^reset secure false$/reset secure true/' "$work/expected" >"$work/adjusted"
            mv "$work/adjusted" "$work/expected"
        fi
        "$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
        "$cli" run "$work/probe.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $release)"
    done
done
