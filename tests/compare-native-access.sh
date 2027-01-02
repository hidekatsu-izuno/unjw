#!/usr/bin/env bash
# Compare module flags only. This probe never loads a native library.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
compiler=${UNJW_REFERENCE_JAVAC:-$(dirname "$reference")/javac}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
flags=()
if [[ $version == 21 ]]; then flags+=(--enable-preview); fi
if [[ ${1:-} == --layer ]]; then
    "$compiler" --release 25 -d "$work/classes" tests/fixtures/{ModuleLayerProbe,LayerNativeProbe}.java
    cd "$work"
    mv 'classes/LayerNativeProbe$Reader.class' classes/reader.bin
    jar cfe app.jar LayerNativeProbe -C classes .
    "$reference" --enable-native-access=ALL-UNNAMED -jar app.jar >expected
    "$cli" wasm --java-version 25 --enable-native-access=ALL-UNNAMED app.jar -o app.wasm
    mv app.jar saved.jar
    "$cli" run app.wasm >actual || { cat actual; exit 1; }
    diff -u expected actual
    echo "PASS child layer native access (Java $version)"
    exit 0
fi
if [[ ${1:-} == --transfer ]]; then
    "$compiler" --release "$version" "${flags[@]}" -d "$work/classes" tests/fixtures/NativeAccessTransfer.java
    cd "$work"
    mv 'classes/nativeprobe/NativeAccessTransfer$Reader.class' classes/reader.bin
    printf 'Enable-Native-Access: ALL-UNNAMED\n' >access.mf
    jar cfem app.jar nativeprobe.NativeAccessTransfer access.mf -C classes .
    flags+=(--enable-native-access=java.sql)
    if [[ $version == 21 ]]; then flags+=(--enable-native-access=ALL-UNNAMED); fi
    "$reference" "${flags[@]}" -jar app.jar >expected
    "$cli" wasm --java-version "$version" "${flags[@]}" app.jar -o app.wasm
    mv app.jar saved.jar
    "$cli" run app.wasm >actual
    diff -u expected actual
    echo "PASS native access in a dynamically defined class (Java $version)"
    exit 0
fi
"$compiler" --release "$version" "${flags[@]}" -d "$work/classes" tests/fixtures/NativeAccessProbe.java
cd "$work"
main=nativeprobe.NativeAccessProbe
compare() {
    local label=$1
    shift
    local -a jvm=(-jar app.jar) path=()
    if [[ $label == named* ]]; then
        jvm=(--module-path app.jar -m probe)
        path=(--module-path modules)
    fi
    "$reference" "${flags[@]}" "$@" "${jvm[@]}" | LC_ALL=C sort >expected
    "$cli" wasm --java-version "$version" "${flags[@]}" "${path[@]}" "$@" app.jar -o app.wasm
    "$cli" run app.wasm | LC_ALL=C sort >actual
    diff -u expected actual
    echo "PASS $label (Java $version)"
}
jar cfe app.jar "$main" -C classes .
compare defaults
compare explicit --enable-native-access=java.sql,ALL-UNNAMED
compare all --add-modules ALL-SYSTEM
printf 'Enable-Native-Access: ALL-UNNAMED\n' >access.mf
jar cfem app.jar "$main" access.mf -C classes .
compare manifest
if [[ $version == 25 ]]; then
    printf 'Enable-Native-Access: java.base\n' >bad.mf
    jar cfem app.jar "$main" bad.mf -C classes .
    expected_status=0 actual_status=0
    "$reference" -jar app.jar >expected 2>expected.err || expected_status=$?
    "$cli" wasm --java-version "$version" app.jar -o app.wasm
    "$cli" run app.wasm >actual 2>actual.err || actual_status=$?
    [[ $expected_status == 1 && $actual_status == 1 && ! -s actual ]]
    diff -u expected.err actual.err
    echo "PASS invalid manifest (Java $version)"
fi
mkdir modules
echo 'module probe {}' >module-info.java
"$compiler" --release "$version" -d classes module-info.java
jar --create --file app.jar --manifest access.mf --main-class "$main" -C classes .
compare named
compare named-explicit --enable-native-access probe
