#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=ImageReaderRegionProbe
if [[ ${1:-} == --rendered ]]; then
    shift
    probe=ImageRenderedProbe
elif [[ ${1:-} == --destination-types ]]; then
    shift
    probe=ImageDestinationProbe
elif [[ ${1:-} == --model-layout ]]; then
    shift
    probe=ImageModelLayoutProbe
elif [[ ${1:-} == --sample-model ]]; then
    shift
    probe=ImageSampleModelProbe
elif [[ ${1:-} == --metadata-selection ]]; then
    shift
    probe=ImageMetadataSelectionProbe
elif [[ ${1:-} == --tiff-stream ]]; then
    shift
    probe=ImageTiffStreamProbe
elif [[ ${1:-} == --gif-stream ]]; then
    shift
    probe=ImageGifStreamProbe
elif [[ ${1:-} == --gif-custom ]]; then
    shift
    probe=ImageGifCustomProbe
elif [[ ${1:-} == --gif-position ]]; then
    shift
    probe=ImageGifPositionProbe
elif [[ ${1:-} == --gif-sort ]]; then
    shift
    probe=ImageGifSortProbe
elif [[ ${1:-} == --gif-rewrite ]]; then
    shift
    probe=ImageGifRewriteProbe
elif [[ ${1:-} == --gif-metadata ]]; then
    shift
    probe=ImageGifMetadataProbe
elif [[ ${1:-} == --wbmp-metadata ]]; then
    shift
    probe=ImageWbmpMetadataProbe
elif [[ ${1:-} == --bmp-format || ${1:-} == --gif-format || ${1:-} == --png-format ]]; then
    native=${1#--}
    shift
    probe=ImageNativeFormatProbe
elif [[ ${1:-} == --bmp-raster ]]; then
    shift
    probe=ImageBmpRasterProbe
elif [[ ${1:-} == --bmp-bands ]]; then
    shift
    probe=ImageBmpBandsProbe
elif [[ ${1:-} == --bmp-destination ]]; then
    shift
    probe=ImageBmpDestinationProbe
elif [[ ${1:-} == --codec-bands ]]; then
    shift
    probe=ImageCodecBandsProbe
elif [[ ${1:-} == --bands ]]; then
    shift
    probe=ImagePngReadBandsProbe
elif [[ ${1:-} == --wide-writers ]]; then
    shift
    probe=ImageWideWriterProbe
elif [[ ${1:-} == --wide-png ]]; then
    shift
    probe=ImagePngWideProbe
elif [[ ${1:-} == --gray-key ]]; then
    shift
    probe=ImageGrayKeyProbe
fi
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
sources=("tests/fixtures/$probe.java")
if [[ $probe == ImageGifPositionProbe ]]; then
    sources+=(tests/fixtures/ImageIoGifProbe.java)
elif [[ $probe == ImageGifStreamProbe ]]; then
    sources+=(tests/fixtures/Image{GifCustom,GifRewrite,GifMetadata,PartialWrite}Probe.java)
elif [[ $probe == ImageGifSortProbe || $probe == ImageGifCustomProbe ]]; then
    sources+=(tests/fixtures/Image{GifRewrite,GifMetadata,PartialWrite}Probe.java)
elif [[ $probe == ImageGifRewriteProbe ]]; then
    sources+=(tests/fixtures/Image{GifMetadata,PartialWrite}Probe.java)
elif [[ $probe == ImageMetadataSelectionProbe ]]; then
    sources+=(tests/fixtures/ImageMetadataProbe.java)
elif [[ $probe == ImageWideWriterProbe ]]; then
    sources+=(tests/fixtures/Image{PngWide,CodecBands}Probe.java)
fi
javac --release 8 -Xlint:-options -d "$work/classes" "${sources[@]}"
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
if [[ $probe == ImageBmpRasterProbe ]]; then
    javac --release 8 -Xlint:-options -d "$work/generator" tests/fixtures/ImageBmpProfileWriter.java tests/fixtures/ImageJpegIccWriter.java
fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    formats=(PNG BMP GIF)
    if (( version >= 9 )); then formats+=(TIFF); fi
    if [[ $probe == ImageCodecBandsProbe ]]; then
        formats=(gif wbmp)
        if (( version >= 9 )); then formats+=(tiff); fi
    fi
    if [[ $probe == ImageRenderedProbe ]]; then
        ref="$work/ref-$version"
        mkdir -p "$ref"
        formats=(png bmp gif wbmp jpeg)
        if (( version >= 9 )); then formats+=(tiff); fi
        (cd "$ref"; "$java" -Djava.awt.headless=true -jar "$work/app.jar" generate "${formats[@]}") >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run --allow-dir "$ref::." "$work/app.wasm" -- read "${formats[@]}" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        # Some JDK writers use backing storage coordinates on wrapped images.
        # Compare unjw with a dense copy of the same visible pixels instead.
        "$java" -Djava.awt.headless=true -jar "$work/app.jar" normalized "${formats[@]}" >"$work/expected"
        "$cli" run "$work/app.wasm" -- wrapped "${formats[@]}" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
        continue
    fi
    if [[ $probe == ImageDestinationProbe ]]; then
        ref="$work/ref-$version"
        mkdir -p "$ref"
        (cd "$ref"; "$java" -Djava.awt.headless=true -jar "$work/app.jar" "$version") >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run --allow-dir "$ref::." "$work/app.wasm" -- "$version" check >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
        continue
    fi
    if [[ $probe == ImageBmpRasterProbe ]]; then
        ref="$work/ref-$version"
        runtime="$work/wasm-$version"
        mkdir -p "$ref" "$runtime"
        (cd "$ref"; "$java" -Djava.awt.headless=true -jar "$work/app.jar") >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run --allow-dir "$runtime::." "$work/app.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        (cd "$runtime"; "$java" -Djava.awt.headless=true -jar "$work/app.jar" check) >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        "$cli" run --allow-dir "$ref::." "$work/app.wasm" -- check >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        "$java" -Djava.awt.headless=true -jar "$work/app.jar" bands >"$work/expected"
        "$cli" run "$work/app.wasm" -- bands >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        reference=$java
        if (( version == 8 )); then
            # Keep checking inputs that 8u514 accepts against that JDK.
            "$java" -Djava.awt.headless=true -jar "$work/app.jar" rle-basic >"$work/expected"
            "$cli" run "$work/app.wasm" -- rle-basic >"$work/actual"
            diff -u "$work/expected" "$work/actual"
            # The Java 8 guest also accepts newer BMP headers and RLE streams.
            reference=${UNJW_BMP_REFERENCE_JAVA:-$(dirname "$(readlink -f "$(command -v javac)")")/java}
        fi
        for test in rle extensions; do
            "$reference" -Djava.awt.headless=true -jar "$work/app.jar" "$test" >"$work/expected"
            "$cli" run "$work/app.wasm" -- "$test" >"$work/actual"
            diff -u "$work/expected" "$work/actual"
        done
        (cd "$ref"; "$java" -Djava.awt.headless=true -jar "$work/app.jar" embedded generate) >"$work/expected"
        "$cli" run --allow-dir "$ref::." "$work/app.wasm" -- embedded >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        (cd "$ref"; "$java" -Djava.awt.headless=true -cp "$work/generator" ImageBmpProfileWriter)
        (cd "$ref"; "$java" -Djava.awt.headless=true -jar "$work/app.jar" profiles numeric) >"$work/expected"
        "$cli" run --allow-dir "$ref::." "$work/app.wasm" -- profiles numeric >"$work/actual"
        # Require exact layout, raw raster hashes and alpha. Only sRGB
        # components converted from an embedded profile allow one unit.
        paste "$work/expected" "$work/actual" | awk -F '\t' '
            {
                if ($1 ~ /^encoded /) {
                    encoded++
                    if (split($1,e," ") != 4 || split($2,a," ") != 4 || a[1] != "encoded") bad=1
                    for (i=2; i<=4; ++i)
                        if (a[i]-e[i]>1 || e[i]-a[i]>1) { print NR, $1, $2; bad=1 }
                    next
                }
                if ($1 !~ /^profiled /) {
                    if ($1 != $2) { print NR, $1, $2; bad=1 }
                    next
                }
                cases++
                n=split($1,e," ")
                if (split($2,a," ") != n || n != 6+4*e[3]*e[4]) { bad=1; next }
                for (i=1; i<=n; ++i) {
                    if (a[i] == e[i]) continue
                    if (i>6 && (i-7)%4 && a[i]-e[i]<=1 && e[i]-a[i]<=1) continue
                    print NR, "field", i, "expected", e[i], "actual", a[i]
                    bad=1
                    break
                }
            }
            END { exit (bad || cases != 90 || encoded != 54) }'
        echo "PASS $probe (Java $version, RLE4, RLE8, embedded PNG and JPEG, V5 profiles)"
        continue
    fi
    if [[ $probe == ImageNativeFormatProbe ]]; then formats=("${native%-format}"); fi
    reference_args=("${formats[@]}")
    if [[ $probe == ImageBmpBandsProbe ]]; then
        reference_args=()
        formats=(strict)
    elif [[ $probe == ImageBmpDestinationProbe ]]; then
        # The JDK BMP reader can corrupt unlike rasters. Compare unjw
        # against an ordinary JDK decode followed by BufferedImage.setRGB.
        reference_args=(converted)
    fi
    "$java" -Djava.awt.headless=true -jar "$work/app.jar" "${reference_args[@]}" >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" -- "${formats[@]}" >"$work/actual"
    if [[ $probe == ImageGifStreamProbe ]]; then
        # With no frame hint, unjw avoids the JDK row loss for heights 2..4.
        # Keep the default interlace check for the seven-row case.
        sed '/^ImageDescriptor imageLeftPosition=0 imageTopPosition=0 imageWidth=4 imageHeight=2 interlaceFlag=TRUE$/s/TRUE$/FALSE/' \
            "$work/expected" >"$work/normalized"
        mv "$work/normalized" "$work/expected"
    elif [[ $probe == ImageGifRewriteProbe ]]; then
        # OpenJDK puts the local sort flag in a reserved bit (ISSUES_OpenJDK.md).
        sed '/^frame=0 flags=[23]$/,/^pixel=/{
            /^LocalColorTable /s/sortFlag=FALSE/sortFlag=TRUE/
        }' "$work/expected" >"$work/normalized"
        mv "$work/normalized" "$work/expected"
    elif [[ $probe == ImageGifSortProbe ]]; then
        sed -e 's/ TRUE 8 8 FALSE / TRUE 8 32 TRUE /' \
            -e 's/ TRUE 8 8 absent / TRUE 8 0 absent /' "$work/expected" >"$work/normalized"
        mv "$work/normalized" "$work/expected"
    fi
    if [[ $probe == ImagePngWideProbe ]]; then
        # Raster rows include all parent samples. Report the first
        # differing component per case instead of printing the entire raster.
        compare_samples() {
            paste "$work/expected" "$work/actual" | awk -v rows="$1" -F '\t' '
                $1 != $2 {
                    n = split($1, expected, " ")
                    m = split($2, actual, " ")
                    for (i = 1; i <= n || i <= m; i++) {
                        if (expected[i] != actual[i]) {
                            print expected[1], "sample", i-2, "expected", expected[i], "actual", actual[i]
                            break
                        }
                    }
                    failed = 1
                }
                END { exit (failed || NR != rows) }'
        }
        compare_samples 194
        "$java" -Djava.awt.headless=true -jar "$work/app.jar" native >"$work/expected"
        "$cli" run "$work/app.wasm" -- native >"$work/actual"
        compare_samples 30
    else
        diff -u "$work/expected" "$work/actual"
    fi
    echo "PASS $probe (Java $version)"
done
