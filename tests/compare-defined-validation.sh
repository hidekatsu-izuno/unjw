#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=DefinedValidationProbe
bodies=(Body)
release=17
if [[ ${1:-} == --initialization ]]; then
    shift
    probe=DefinedInitializationProbe
    bodies=(Action Create ByName)
elif [[ ${1:-} == --construction ]]; then
    shift
    probe=DefinedConstructionProbe
    bodies=(AbstractType Choice)
    release=8
elif [[ ${1:-} == --archive-members ]]; then
    shift
    probe=DefinedArchiveMemberProbe
    bodies=(Reader)
    release=8
elif [[ ${1:-} == --file-services ]]; then
    shift
    probe=DefinedFileServicesProbe
    bodies=(Reader)
elif [[ ${1:-} == --class-bundle ]]; then
    shift
    probe=DefinedClassBundleProbe
    bodies=(Reader Messages Missing Broken)
elif [[ ${1:-} == --bundle-control ]]; then
    shift
    probe=DefinedBundleControlProbe
    bodies=(Reader)
elif [[ ${1:-} == --bundle-cache ]]; then
    shift
    probe=DefinedBundleCacheProbe
    bodies=(Reader Peer)
elif [[ ${1:-} == --foreign-state ]]; then
    shift
    probe=DefinedForeignStateProbe
    bodies=(Reader)
    release=25
elif [[ ${1:-} == --parallel-loader ]]; then
    shift
    probe=DefinedParallelLoaderProbe
    bodies=(Child)
    release=8
elif [[ ${1:-} == --shared-services ]]; then
    shift
    probe=DefinedSharedServicesProbe
    bodies=(Reader)
elif [[ ${1:-} == --awt-state ]]; then
    shift
    probe=DefinedAwtStateProbe
    bodies=(Reader)
    release=8
elif [[ ${1:-} == --stream-state ]]; then
    shift
    probe=DefinedStreamStateProbe
    bodies=(Reader)
elif [[ ${1:-} == --descriptor-state ]]; then
    shift
    probe=DefinedDescriptorStateProbe
    bodies=(Reader)
elif [[ ${1:-} == --jmx-arrays ]]; then
    shift
    probe=DefinedJmxArraysProbe
    bodies=(Reader)
    release=8
elif [[ ${1:-} == --random-state ]]; then
    shift
    probe=DefinedRandomStateProbe
    bodies=(Reader)
elif [[ ${1:-} == --collection-state ]]; then
    shift
    probe=DefinedCollectionStateProbe
    bodies=(Reader)
elif [[ ${1:-} == --gatherer-state ]]; then
    shift
    probe=DefinedGathererStateProbe
    bodies=(Reader)
    release=25
elif [[ ${1:-} == --class-file-state ]]; then
    shift
    probe=DefinedClassFileStateProbe
    bodies=(Reader)
    release=25
elif [[ ${1:-} == --runtime-services ]]; then
    shift
    probe=DefinedRuntimeServicesProbe
    bodies=(Reader)
elif [[ ${1:-} == --enum-map ]]; then
    shift
    probe=DefinedEnumMapProbe
    bodies=(Reader)
    release=8
elif [[ ${1:-} == --builtin-state ]]; then
    shift
    probe=DefinedBuiltinStateProbe
    bodies=(Reader)
    release=8
elif [[ ${1:-} == --static-reference ]]; then
    shift
    probe=DefinedStaticReferenceProbe
    bodies=(Reader)
    release=8
elif [[ ${1:-} == --field-order ]]; then
    shift
    probe=DefinedFieldOrderProbe
    bodies=(Instance Failure)
    release=8
elif [[ ${1:-} == --order ]]; then
    shift
    probe=DefinedAccessorOrderProbe
    bodies=(Action Create Receiver)
    release=8
fi
javac --release "$release" -Xlint:-options -d "$work/c" "tests/fixtures/$probe.java"
if [[ $probe == DefinedBundleControlProbe ]]; then
    mkdir -p "$work/c/META-INF/services"
    echo 'DefinedBundleControlProbe$Provider' >"$work/c/META-INF/services/java.util.spi.ResourceBundleControlProvider"
fi
if [[ $probe == DefinedBundleCacheProbe || $probe == DefinedBundleControlProbe ]]; then
    echo 'message=ok' >"$work/c/ProbeMessages.properties"
fi
if [[ $probe == DefinedFileServicesProbe ]]; then
    javac --release "$release" -d "$work/c" tests/fixtures/FileSystemsProbe.java
    mkdir -p "$work/c/META-INF/services"
    echo 'FileSystemsProbe$ExtraProvider' > "$work/c/META-INF/services/java.nio.file.spi.FileSystemProvider"
    echo 'DefinedFileServicesProbe$Detector' > "$work/c/META-INF/services/java.nio.file.spi.FileTypeDetector"
fi
for body in "${bodies[@]}"; do
    name=$body
    if [[ $body == Body ]]; then name=body; fi
    if [[ $probe == DefinedConstructionProbe ]]; then
        cp "$work/c/$probe\$$body.class" "$work/c/$name.bin"
    else
        mv "$work/c/$probe\$$body.class" "$work/c/$name.bin"
    fi
done
jar cfe "$work/app.jar" "$probe" -C "$work/c" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ {sub(/^1\./, "", $3); print $3}')
    "$java" -jar "$work/app.jar" > "$work/reference"
    if [[ $probe == DefinedRandomStateProbe ]]; then
        "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        # Random values are intentionally unpredictable. Verify the storage
        # keys as well as behavior across the two class definitions.
        for key in java/util/Collections/shuffleRandom java/util/SplittableRandom/defaultSeed \
                   Xoshiro256PlusPlus/defaultSeed L64X128MixRandom/defaultSeed; do
            grep -aFq "$key"$'\x03' "$work/app.wasm"
            if [[ $key == */defaultSeed ]]; then
                grep -aFq "${key}Initialized"$'\x03' "$work/app.wasm"
            fi
        done
        "$cli" run --allow-dir "" "$work/app.wasm" > "$work/actual"
    elif [[ $probe == DefinedAwtStateProbe ]]; then
        # Exercise fresh guest state for every setting while reusing the same
        # compiled module and, on Linux, its process-independent native code.
        "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        cache=()
        if [[ $(uname -s) == Linux ]]; then cache=(--aot-cache-dir "$work/cache-$version"); fi
        run=("$cli" run --allow-dir "" "${cache[@]}" "$work/app.wasm")
        "${run[@]}" > "$work/actual"
        for rate in off -2 0 2147483647; do
            "$java" -jar "$work/app.jar" "$rate" >> "$work/reference"
            "${run[@]}" -- "$rate" >> "$work/actual"
        done
    else
        "$cli" run --java-version "$version" --allow-dir "" "$work/app.jar" > "$work/actual"
    fi
    diff -u "$work/reference" "$work/actual"
    echo "PASS $probe (Java $version)"
done
