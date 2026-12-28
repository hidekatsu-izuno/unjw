#!/usr/bin/env bash
# These expectations include fixes newer than the reference JDKs.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
if (( $# == 0 )); then set -- 8 11 17 21 25; fi
mkdir "$work/files"
printf abc >"$work/files/data"
probes=(LocalTimePrintfProbe CoreLibraryBugsProbe PropertiesXmlWhitespaceProbe
        ModuleVersionHashProbe CoreLibraryNamesProbe CoreLibrarySetProbe MemoryUsageNullProbe CatalogNullSystemProbe
        RegionalOrderProbe StylesheetPrefixProbe StylesheetSpaceProbe
        XmlDeclarationProbe SaxSubsetProbe MonitorReentryProbe ProviderAliasProbe
        SignedObjectFilterProbe KeyStoreChainProbe UnsignedConvolutionProbe ImageColorWriteProbe ImageDestinationErrorProbe PngGrayKeyProbe PngAlphaMetadataProbe BmpPaletteSizeProbe JpegCompressionModeProbe GraphicsThinStrokeProbe ScaledStrokeProbe ForcedBreakProbe CubicRepeatedProbe LargeArcProbe NegativeExtentProbe ImageModelProbe CmykTransferProbe RenderingHintsEqualityProbe ImageRangeProbe RotatedGlyphProbe BorderConstraintProbe HangulLayoutProbe ComponentVisibilityProbe AppletPropertyProbe BeanInfoVariantProbe BeanPropertyOverrideProbe AccessibleRoleNameProbe
        AiffChunkProbe BeanContextParentProbe AccessibleBundleProbe CardRemovalProbe
        CoreLibraryArchiveProbe CoreLibraryPreferencesProbe CoreLibraryIoProbe CoreLibraryTextProbe
        CoreLibraryZipFsProbe CoreLibraryPckProbe CoreLibraryCycleProbe CoreLibraryDateProbe CoreLibraryHandlerProbe CoreLibraryRowSetProbe)
if [[ $(uname) == Linux ]]; then probes+=(CoreLibraryProcessProbe); fi
if [[ ${UNJW_TEST_LARGE_BITSET:-0} == 1 ]]; then probes+=(BitSetCapacityProbe); fi
for probe in "${probes[@]}"; do
    release=8
    case "$probe" in
        ModuleVersionHashProbe|CoreLibraryZipFsProbe|CatalogNullSystemProbe|SignedObjectFilterProbe|PngGrayKeyProbe|HangulLayoutProbe|BeanPropertyOverrideProbe)
            release=11 ;;
    esac
    sources=("tests/fixtures/$probe.java")
    options=()
    if [[ $probe == KeyStoreChainProbe ]]; then
        # A key without a certificate, and a non-ASCII dNSName in an optional extension.
        openssl req -new -x509 -newkey rsa:2048 -nodes -keyout "$work/key.pem" \
            -out "$work/files/invalid-san.pem" -days 1 -subj /CN=localhost \
            -addext 'subjectAltName=DER:30:05:82:03:E2:84:A1' 2>"$work/req.log" || { cat "$work/req.log" >&2; exit 1; }
        openssl pkcs12 -export -nocerts -inkey "$work/key.pem" -name solo \
            -passout pass:changeit -out "$work/files/solo.p12"
    elif [[ $probe == CoreLibraryRowSetProbe ]]; then
        java tests/fixtures/GenerateRowSetAdapters.java --borrowed >"$work/Drivers.java"
        sources+=("$work/Drivers.java")
    elif [[ $probe == CoreLibraryProcessProbe ]]; then
        cat >"$work/exit-print" <<'END'
#!/bin/sh
trap 'printf O; printf E >&2; exit 42' TERM
printf R
for i in 1 2 3 4 5 6 7 8 9 10; do /bin/sleep 0.2; done
END
        chmod 700 "$work/exit-print"
        options+=(--allow-process "exit-print=$work/exit-print")
    elif [[ $probe == CoreLibraryHandlerProbe ]]; then
        cat >"$work/ExternalHandler.java" <<'END'
import java.util.logging.*;
public class ExternalHandler extends Handler {
    public void publish(LogRecord record) {}
    public void flush() {}
    public void close() {}
}
END
        javac --release 8 -Xlint:-options -d "$work/ext" "$work/ExternalHandler.java"
        jar cf "$work/files/handlers.jar" -C "$work/ext" .
    fi
    javac --release "$release" -encoding UTF-8 -Xlint:-options -d "$work/$probe" "${sources[@]}"
    if [[ $probe == CoreLibraryArchiveProbe ]]; then
        printf 'msg=preferred\n' >"$work/$probe/message_nn_NO.properties"
        printf 'msg=old\n' >"$work/$probe/message_no_NO_NY.properties"
        mkdir -p "$work/files/dir!" "$work/resources"
        printf ABC >"$work/resources/item"
        printf 'msg=ok\n' >"$work/resources/archive.properties"
        jar cf "$work/files/dir!/probe.jar" -C "$work/resources" .
    fi
    if [[ $probe == CoreLibraryZipFsProbe ]]; then
        javac --release 11 -d "$work/$probe" tests/fixtures/FileSystemsProbe.java
        mkdir -p "$work/$probe/META-INF/services"
        echo 'FileSystemsProbe$ExtraProvider' >"$work/$probe/META-INF/services/java.nio.file.spi.FileSystemProvider"
        python3 - "$work/files" <<'PYZIP'
from pathlib import Path
import struct, sys, zipfile
root = Path(sys.argv[1])
for name in ["bad.zip", "bad.custom"]:
    (root / name).write_bytes(b"broken")
with zipfile.ZipFile(root / "base.zip", "w") as z:
    z.writestr("item", b"ABC")
data = (root / "base.zip").read_bytes()
end = data.index(b"PK\x05\x06")
start = data.index(b"PK\x01\x02")
for name, size in [("control.zip", end - start), ("length.zip", 0)]:
    footer = struct.pack("<4sQ2H2I4Q", b"PK\x06\x06", 44, 45, 45, 0, 0, 1, 1, size, start)
    locator = struct.pack("<4sIQI", b"PK\x06\x07", 0, end, 1)
    (root / name).write_bytes(data[:end] + footer + locator + data[end:end+8] + b"\xff"*12 + b"\0\0")
PYZIP
    fi
    if [[ $probe == AccessibleBundleProbe ]]; then
        mkdir -p "$work/$probe/labels"
        printf 'custom=English\n' >"$work/$probe/labels/states_en_GB.properties"
        printf 'custom=Francais\n' >"$work/$probe/labels/states_fr.properties"
    fi
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
    for version in "$@"; do
        if (( version < release )); then continue; fi
        echo "$probe (Java $version)"
        "$cli" run "${options[@]}" --java-version "$version" --allow-dir "$work/files::." "$work/$probe.jar" -- "$version"
        if [[ $probe == CoreLibraryPreferencesProbe ]]; then
            map="$work/files/prefs-$version/.systemPrefs/prefs.xml"
            grep -q 'version="1.1"' "$map"
            "$cli" run "${options[@]}" --java-version "$version" --allow-dir "$work/files::." "$work/$probe.jar" -- "$version" read
            # Previous releases emitted XML 1.0 with the same references.
            sed -i 's/version="1.1"/version="1.0"/' "$map"
            "$cli" run "${options[@]}" --java-version "$version" --allow-dir "$work/files::." "$work/$probe.jar" -- "$version" read
        fi
    done
done
