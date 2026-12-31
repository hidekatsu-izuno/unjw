#!/usr/bin/env bash
# The API JAR is available only to javac and to the reference VM.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo="${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}"
api="$repo/jakarta/validation/jakarta.validation-api/3.1.1/jakarta.validation-api-3.1.1.jar"
hv="$repo/org/hibernate/validator/hibernate-validator/9.1.6.Final/hibernate-validator-9.1.6.Final.jar"
deps="$api:$hv:$repo/com/fasterxml/classmate/1.8.0/classmate-1.8.0.jar:$repo/org/jboss/logging/jboss-logging/3.6.3.Final/jboss-logging-3.6.3.Final.jar"
deps="$deps:$repo/org/apache/tomcat/embed/tomcat-embed-el/11.0.27/tomcat-embed-el-11.0.27.jar"
probes=(ValidationBeanProbe ValidationCascadeProbe ValidationConvertedSequenceProbe ValidationConversionErrorProbe ValidationContainerProbe ValidationTypeBoundProbe ValidationMappingMultipleBoundsProbe ValidationWildcardProbe ValidationEnclosingProbe ValidationViolationProbe ValidationLinkedProbe ValidationCompositionProbe ValidationPathProbe ValidationDefaultSequenceProbe ValidationIndependentGroupsProbe ValidationSharedSequenceProbe ValidationMixedGroupsProbe ValidationDescriptorProbe ValidationNumericTextProbe ValidationBeanInfoProbe ValidationMessagesProbe ValidationFinderProbe ValidationImplicitGroupProbe ValidationProviderProbe ValidationGenericProbe ValidationExecutableInfoProbe ValidationExecutableProbe ValidationArgumentProbe ValidationOverrideProbe ValidationBridgeProbe ValidationCovariantProbe ValidationDeclaredValidatorProbe ValidationParallelReturnProbe ValidationForwardProbe ValidationInheritedProbe ValidationOverrideErrorProbe ValidationTargetProbe ValidationLocaleProbe ValidationScriptProbe ValidationCallbackProbe ValidationEmailProbe ValidationExtractorProbe ValidationUnwrapProbe ValidationUnwrapSelectionProbe ValidationGenericUnwrapProbe ValidationContextProbe ValidationClockProbe ValidationInterpolationProbe ValidationFormatProbe ValidationFormatChoiceProbe ValidationFormatConcatProbe ValidationNestedFormatProbe ValidationExpressionRecoveryProbe ValidationFormatSourceProbe ValidationQuotedNumberProbe ValidationPropertyProbe ValidationExpressionProbe ValidationArithmeticProbe ValidationCalculationProbe ValidationConfigurationProbe ValidationConfigurationStateProbe ValidationStreamProbe ValidationMappingSelectionProbe ValidationMappingExecutableSelectionProbe ValidationMappingInheritanceProbe ValidationMappingChainProbe ValidationMappingOverrideChainProbe ValidationMappingProgrammaticProbe ValidationMappingVariantsProbe ValidationMappingRuntimeSizeProbe ValidationMappingRuntimeLongProbe ValidationMappingNestedSizeProbe ValidationMappingDigitsProbe ValidationMappingSubsetProbe ValidationMappingCombinedProbe ValidationMappingTemplateProbe ValidationMappingMembersProbe ValidationMappingConstraintSlotsProbe ValidationMappingNamespaceProbe ValidationMappingLegacyProbe ValidationMappingModuleProbe ValidationMappingGroupProbe ValidationMappingConstantProbe ValidationMappingAliasProbe ValidationMappingCallProbe ValidationExtractorStateProbe ValidationCascadeExtractorProbe ValidationRuntimeExtractorProbe ValidationStandardExtractorProbe ValidationTraversalProbe ValidationNamesProbe ValidationFactoryProbe ValidationServiceIdentity ValidationInterpolatorProbe ValidationDelegateProbe ValidationDynamicTemplateProbe ValidationPrimitiveAttributeProbe ValidationDynamicElProbe ValidationDynamicPathProbe ValidationConcatProbe ValidationEmptyProbe ValidationXmlProbe ValidationXmlProviderProbe ValidationXmlMissingProviderProbe ValidationXmlErrorProbe ValidationXmlConstructorProbe ValidationMappingProbe ValidationMappingErrorProbe ValidationMappingMethodsProbe ValidationMappingContainerProbe ValidationMappingWildcardProbe ValidationMappingCustomProbe ValidationMappingDefinitionProbe ValidationMappingValidatorChoiceProbe ValidationMappingFiniteProbe ValidationMappingEnumsProbe ValidationMappingFloatingProbe ValidationMappingArraysProbe ValidationMappingClassesProbe ValidationMappingOverridesProbe ValidationMappingLimitsProbe ValidationMappingDecimalsProbe ValidationMappingNestedProbe ValidationMappingNestedOverrideProbe ValidationMappingMessageOverrideProbe ValidationMappingMessagePolicyProbe ValidationMappingPatternOverridesProbe ValidationMappingSiblingProbe ValidationMappingScalarsProbe ValidationMappingTextProbe ValidationMappingValidatorBoundsProbe ValidationMappingValidatorValuesProbe ValidationMappingExtendProbe ValidationMappingScalarProbe ValidationMappingMismatchProbe ValidationValidatorTypeProbe ValidationDynamicPropertyProbe ValidationIndexedPropertyProbe ValidationComputedIndexProbe ValidationBigNumberProbe ValidationComparisonProbe ValidationLiteralPredicateProbe ValidationDynamicNumberProbe)
if [[ -n ${VALIDATION_PROBE:-} ]]; then probes=("$VALIDATION_PROBE"); fi
mixed_xml=false
if [[ ${1:-} == --xml-encodings ]]; then
    shift
    probes=(ValidationMappingSelectionProbe)
    mixed_xml=true
fi
if (($# == 0)); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
compare_probe() {
    local main=$1 flags=$2
    shift 2
    javac ${flags:+"$flags"} --release 17 -cp "$api" -d "$work/$main" "tests/fixtures/$main.java"
    if compgen -G "tests/fixtures/$main/ValidationMessages*.properties" >/dev/null; then
        cp "tests/fixtures/$main/"ValidationMessages*.properties "$work/$main/"
    fi
    if [[ -d tests/fixtures/$main/META-INF ]]; then
        cp -R "tests/fixtures/$main/META-INF" "$work/$main/"
    fi
    if [[ -d tests/fixtures/$main/example ]]; then
        cp -R "tests/fixtures/$main/example" "$work/$main/"
    fi
    if [[ $mixed_xml == true ]]; then
        # Keep repository fixtures readable. Convert only the temporary JAR inputs.
        python3 - "$work/$main/META-INF" <<'PY'
from pathlib import Path
import sys

for name, encoding in (("validation", "UTF-16"), ("defaults", "UTF-16LE"), ("optional", "UTF-16BE")):
    path = Path(sys.argv[1], name + ".xml")
    xml = f'<?xml version="1.0" encoding="{encoding}"?>\n' + path.read_text(encoding="utf-8")
    path.write_bytes(xml.encode(encoding))
PY
    fi
    local entry="$main"
    if [[ $main == ValidationMapping* ]]; then entry="example.$main"; fi
    jar cfe "$work/app.jar" "$entry" -C "$work/$main" .
    if [[ $main == ValidationMappingArraysProbe ]]; then
        javac --release 17 -cp "$api:$work/app.jar" -d "$work/oracle" tests/fixtures/ValidationMappingArraysReference.java
    fi
    for java in "$@"; do
        version=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ {print $3}')
        # Overlapping sequences vary by VM in Hibernate Validator. Check the
        # Jakarta Validation 3.1 sequence rules independently of its iteration order.
        case "$main" in
            ValidationSharedSequenceProbe) echo 'PASS shared sequence constraints' > "$work/expected" ;;
            ValidationMixedGroupsProbe) cp tests/fixtures/ValidationMixedGroupsProbe.expected "$work/expected" ;;
            ValidationMappingArraysProbe)
                # Validation 3.1 §9.1.3 permits primitive arrays. HV 9.1.6.Final
                # fails in the XML reader, so use the equivalent Java annotations.
                "$java" -cp "$deps:$work/app.jar:$work/oracle" example.ValidationMappingArraysReference > "$work/expected"
                ;;
            ValidationMappingMultipleBoundsProbe)
                # Jakarta Validation 3.1 §5.7.4 requires an ambiguity error for
                # Comparable<?> and CharSequence. HV 9.1.6.Final picks CharSequence.
                "$java" -cp "$deps:$work/app.jar" "$entry" > "$work/reference"
                grep -qx 'generic/1' "$work/reference"
                sed 's|^generic/1$|generic/unexpected|' "$work/reference" > "$work/expected"
                ;;
            ValidationNestedFormatProbe)
                "$java" -cp "$deps:$work/app.jar" "$entry" > "$work/reference"
                # Hibernate Validator 9.1.6.Final retains earlier output within each expression.
                python3 - "$work/reference" > "$work/expected" <<'PYTHON'
import sys
from pathlib import Path

lines = Path(sys.argv[1]).read_text().splitlines()
if len(lines) != 4 or lines[1::2] != ["PCCNC", "PCCNC"]:
    raise SystemExit(f"Unexpected getter order or output: {lines}")
for offset, prefix in ((0, ""), (2, "dynamic/")):
    shared = prefix + "[0012]outer=[0012]| %03d012| itemitem07| "
    if not lines[offset].startswith(shared) or not lines[offset].endswith("| 0012| ok| 07"):
        raise SystemExit(f"Unexpected reference formatting: {lines[offset]}")
    lines[offset] = prefix + "outer=[0012]| 012| item07| " + lines[offset][len(shared):]
print(*lines, sep=chr(10))
PYTHON
                ;;
            *) "$java" -cp "$deps:$work/app.jar" "$entry" > "$work/expected" ;;
        esac
        "${UNJW_CLI:-target/debug/unjw}" run --java-version "$version" "$work/app.jar" > "$work/actual"
        if [[ "$main" == ValidationScriptProbe ]]; then
            # The parent of a script bundle can persist across region changes
            # in the reference VM. Test script-only requests in a fresh VM.
            "$java" -cp "$deps:$work/app.jar" "$entry" sr-Latn zh-Hans >> "$work/expected"
            "${UNJW_CLI:-target/debug/unjw}" run --java-version "$version" "$work/app.jar" -- sr-Latn zh-Hans >> "$work/actual"
        fi
        # Additional spec assertions cover cases where the reference
        # provider is order-dependent or traverses unrelated properties.
        case "$main" in
            ValidationMappingMessagePolicyProbe)
                local template='${validatedValue + 7}/${validatedValue-2}/${ validatedValue * 3 }/${validatedValue + 9223372036854775807}/${validatedValue + }/{value}/${ validatedValue }'
                "$java" -cp "$deps:$work/app.jar" "$entry" "$template" >> "$work/expected"
                "${UNJW_CLI:-target/debug/unjw}" run --java-version "$version" "$work/app.jar" -- "$template" >> "$work/actual" ;;
            ValidationMappingTextProbe|ValidationMappingScalarsProbe|ValidationMappingFiniteProbe|ValidationMappingEnumsProbe|ValidationMappingFloatingProbe|ValidationMappingArraysProbe|ValidationMappingClassesProbe|ValidationMappingOverridesProbe|ValidationMappingLimitsProbe|ValidationMappingDecimalsProbe|ValidationMappingNestedProbe|ValidationMappingPatternOverridesProbe|ValidationConfigurationStateProbe|ValidationStreamProbe|ValidationMappingProbe|ValidationMappingCallProbe|ValidationMappingDefinitionProbe|ValidationMappingCombinedProbe|ValidationMappingExecutableSelectionProbe|ValidationMappingVariantsProbe|ValidationTraversalProbe|ValidationTargetProbe|ValidationForwardProbe|ValidationRuntimeExtractorProbe|ValidationStandardExtractorProbe)
                "${UNJW_CLI:-target/debug/unjw}" run --java-version "$version" "$work/app.jar" -- spec ;;
        esac
        diff -u "$work/expected" "$work/actual"
        echo "PASS $main${flags:+ $flags} Java $version"
    done
}
for main in "${probes[@]}"; do
    compare_probe "$main" "" "$@"
    if [[ "$main" == ValidationNamesProbe || "$main" == ValidationProviderProbe || "$main" == ValidationExecutableInfoProbe || "$main" == ValidationExecutableProbe || "$main" == ValidationOverrideProbe || "$main" == ValidationBridgeProbe || "$main" == ValidationExtractorProbe ]]; then
        compare_probe "$main" -parameters "$@"
    fi
done
