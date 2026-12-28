#!/usr/bin/env bash
# These expectations include fixes for unresolved OpenJDK reports.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
if (( $# == 0 )); then set -- 8 11 17 21 25; fi
status=0
for probe in OpenJdkSerialRefProbe OpenJdkStrictRfcProbe OpenJdkLdcIndexProbe OpenJdkReflectTypesProbe OpenJdkSequencedProbe OpenJdkNamingEscapeProbe OpenJdkConstructorAnnotationProbe OpenJdkReplaceAllProbe OpenJdkSortedRangeProbe OpenJdkScannerPositionProbe OpenJdkImageSkipProbe OpenJdkCookieExpiryProbe OpenJdkTextBoundaryProbe OpenJdkManifestFoldProbe OpenJdkTransferTypeProbe OpenJdkFormatPrecisionProbe OpenJdkWeakIteratorProbe OpenJdkNumberSymbolsProbe OpenJdkXmlProbe OpenJdkUrlReferenceProbe OpenJdkImageOpProbe OpenJdkRasterProbe OpenJdkArrayRangeProbe OpenJdkColorComposeProbe OpenJdkSkipSetProbe OpenJdkMapWireProbe OpenJdkCheckedGroupingProbe OpenJdkInflaterFinishProbe OpenJdkCalendarHashProbe OpenJdkPcmProbe OpenJdkBeanOverloadProbe OpenJdkImageModelProbe OpenJdkCoordinateProbe OpenJdkRangeMimeProbe OpenJdkCodecProbe OpenJdkStreamProbe OpenJdkWeekProbe OpenJdkXmlOutputProbe OpenJdkBulkProbe OpenJdkArchiveProbe OpenJdkRegexProbe OpenJdkFormatProbe OpenJdkZipFsProbe OpenJdkNetworkProbe OpenJdkGeometryProbe OpenJdkSqlProbe OpenJdkPaddingProbe OpenJdkIoProbe OpenJdkTextCollectionsProbe OpenJdkViewsProbe OpenJdkUnresolvedProbe OpenJdkLibraryProbe StaxAttributeEscapeProbe ForeignOverflowProbe; do
    release=8
    if [[ $probe == OpenJdkMapWireProbe ]]; then release=11; fi
    if [[ $probe == OpenJdkSequencedProbe || $probe == OpenJdkViewsProbe || $probe == OpenJdkSortedRangeProbe ]]; then release=21; fi
    if [[ $probe == OpenJdkLdcIndexProbe || $probe == ForeignOverflowProbe || $probe == OpenJdkCoordinateProbe ]]; then release=25; fi
    javac --release "$release" -encoding UTF-8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    if [[ $probe == OpenJdkUrlReferenceProbe ]]; then
        printf A > "$work/$probe/😀.txt"
    fi
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
    for version in "$@"; do
        if (( version < release )); then continue; fi
        echo "$probe (Java $version)"
        "$cli" run --java-version "$version" "$work/$probe.jar" -- "$version" || status=1
    done
done
exit "$status"
