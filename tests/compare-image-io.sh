#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=ImageIoProbe
if [[ ${1:-} == --bitmap ]]; then
    shift
    probe=ImageIoBitmapProbe
elif [[ ${1:-} == --png-text ]]; then
    shift
    probe=ImagePngTextProbe
elif [[ ${1:-} == --png-metadata ]]; then
    shift
    probe=ImagePngMetadataProbe
elif [[ ${1:-} == --passes ]]; then
    shift
    probe=ImagePngPassProbe
elif [[ ${1:-} == --png-spi ]]; then
    shift
    probe=ImagePngWriterSpiProbe
elif [[ ${1:-} == --png-components ]]; then
    shift
    probe=ImagePngComponentsProbe
elif [[ ${1:-} == --png-associated ]]; then
    shift
    probe=ImagePngAssociatedProbe
elif [[ ${1:-} == --bands ]]; then
    shift
    probe=ImagePngBandsProbe
elif [[ ${1:-} == --gray ]]; then
    shift
    probe=GrayPngWriterProbe
elif [[ ${1:-} == --cache ]]; then
    shift
    probe=ImageIoCacheProbe
elif [[ ${1:-} == --resource ]]; then
    shift
    probe=ImageIoResourceProbe
    mkdir -p "$work/classes"
    printf %s 'R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAkwBADs=' | base64 -d >"$work/classes/pixel.gif"
fi
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
sources=("tests/fixtures/$probe.java")
if [[ $probe == ImagePngComponentsProbe ]]; then
    sources+=(tests/fixtures/ImagePngAssociatedProbe.java tests/fixtures/ImageJpegCmykProbe.java)
fi
if [[ $probe == ImagePngMetadataProbe ]]; then sources+=(tests/fixtures/ImagePngWideProbe.java); fi
javac --release 8 -Xlint:-options -d "$work/classes" "${sources[@]}"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    ref="$work/ref-$version"
    runtime="$work/wasm-$version"
    mkdir -p "$ref" "$runtime"
    reference_args=()
    if [[ $probe == ImagePngComponentsProbe ]]; then
        reference_args+=(srgb-reference)
    fi
    if [[ $probe == ImagePngTextProbe && $version == 21 ]]; then
        # OpenJDK 21.0.2 predates the 256 KiB limit used in all unjw releases.
        reference_args+=(limit-reference)
    fi
    (cd "$ref"; "$java" -Djava.awt.headless=true -jar "$work/app.jar" "${reference_args[@]}") >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "$runtime::." "$work/app.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    if [[ $probe == ImagePngTextProbe ]]; then
        "$cli" run --allow-dir "$runtime::." "$work/app.wasm" -- chunk-order >"$work/chunk-order"
    fi
    if [[ $probe == ImagePngMetadataProbe ]]; then
        # OpenJDK leaves a negative chunk length in this case (ISSUES_OpenJDK.md).
        # unjw must omit the incompatible key and round-trip every pixel.
        "$cli" run --allow-dir "$runtime::." "$work/app.wasm" -- incompatible >"$work/incompatible"
        echo "PASS $probe (Java $version, including incompatible transparency)"
        continue
    fi
    if [[ $probe == ImagePngWriterSpiProbe || $probe == ImagePngTextProbe || $probe == ImagePngBandsProbe || $probe == ImageIoResourceProbe || $probe == ImageIoCacheProbe ]]; then
        echo "PASS $probe (Java $version)"
        continue
    fi
    if [[ $probe == ImageIoBitmapProbe ]]; then
        "$java" -Djava.awt.headless=true -jar "$work/app.jar" "$runtime/sample.bmp" "$runtime/sample.wbmp" >"$work/expected"
        "$cli" run --allow-dir "$ref::." "$work/app.wasm" -- sample.bmp sample.wbmp >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
        continue
    fi
    if [[ $probe == GrayPngWriterProbe || $probe == ImagePngPassProbe ||
          $probe == ImagePngComponentsProbe || $probe == ImagePngAssociatedProbe ]]; then
        (cd "$runtime"; "$java" -Djava.awt.headless=true -jar "$work/app.jar" check) >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        "$cli" run --allow-dir "$ref::." "$work/app.wasm" -- check >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
        continue
    fi
    # Exchange PNG output to catch symmetric channel-order or alpha mistakes.
    "$java" -Djava.awt.headless=true -jar "$work/app.jar" "$runtime/encoded.png" >"$work/expected"
    "$cli" run --allow-dir "$ref::." "$work/app.wasm" -- encoded.png >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS ImageIoProbe (Java $version)"
done
