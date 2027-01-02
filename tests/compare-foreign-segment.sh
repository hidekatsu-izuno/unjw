#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [[ ${1:-} == --profiles ]]; then
    # The reference JDK 21 still exposes preview classes. The runtime intentionally omits them.
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ForeignAvailability.java
    jar cfe "$work/profiles.jar" ForeignAvailability -C "$work/classes" .
    interfaces=(java.lang.foreign.{MemorySegment,MemoryLayout,ValueLayout,Arena,SegmentAllocator,PaddingLayout,SequenceLayout,GroupLayout,StructLayout,UnionLayout,MemoryLayout\$PathElement,FunctionDescriptor,AddressLayout})
    for version in 8 11 17 21 25; do
        "$cli" wasm --java-version "$version" "$work/profiles.jar" -o "$work/profiles.wasm"
        "$cli" run "$work/profiles.wasm" -- "${interfaces[@]}" >"$work/actual"
        for name in "${interfaces[@]}"; do
            if [[ $version == 25 ]]; then
                echo "$name true"
            else
                echo absent
            fi
        done >"$work/expected"
        diff -u "$work/expected" "$work/actual"
        echo "PASS ForeignAvailability (Java $version)"
    done
    exit
fi
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
probes=(
    ForeignPrimitiveProbe ForeignSegmentProbe ForeignRangeProbe ForeignBufferProbe ForeignLayoutProbe
    ForeignArenaProbe ForeignAutoCleanupProbe ForeignAllocateFromProbe ForeignStringProbe ForeignSlicingProbe
    ForeignArrayCopyProbe ForeignLayoutCopyProbe ForeignValueNameProbe
    ForeignPaddingProbe ForeignSequenceProbe ForeignGroupProbe ForeignPathProbe
    ForeignDescriptorProbe ForeignHandlesProbe ForeignVarHandleProbe ForeignAddressProbe ForeignReinterpretProbe
    ForeignElementsProbe ForeignUnmappedProbe
)
for probe in "${probes[@]}"; do
    mkdir -p "$work/$probe"
    javac --release 25 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
    for java in "$@"; do
        version=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
        "$java" --enable-native-access=ALL-UNNAMED -Djava.awt.headless=true -jar "$work/$probe.jar" >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
        "$cli" run "$work/$probe.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        if [[ $probe == ForeignAddressProbe ]]; then
            "$cli" run "$work/$probe.wasm" -- --guest-guards >"$work/actual"
            cat >"$work/expected" <<'EXPECTED'
path-unmapped java.lang.UnsupportedOperationException
unmapped java.lang.UnsupportedOperationException
buffer java.lang.UnsupportedOperationException
unrelated java.lang.UnsupportedOperationException
closed java.lang.IllegalStateException
reread java.lang.IllegalStateException
path-closed java.lang.IllegalStateException
EXPECTED
            diff -u "$work/expected" "$work/actual"
        fi
        if [[ $probe == ForeignReinterpretProbe ]]; then
            "$cli" run "$work/$probe.wasm" -- --guest-guards >"$work/actual"
            cat >"$work/expected" <<'EXPECTED'
too wide java.lang.UnsupportedOperationException
past end java.lang.UnsupportedOperationException
other owner java.lang.IllegalStateException
retired java.lang.UnsupportedOperationException
EXPECTED
            diff -u "$work/expected" "$work/actual"
        fi
        echo "PASS $probe (Java $version)"
    done
done
