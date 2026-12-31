#!/usr/bin/env bash
# Run through tools/low-load after building the CLI with or without native-access.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
jdk=$(dirname "$(dirname "$(realpath "$(command -v javac)")")")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
case $(uname -s) in
    Linux) platform=linux; lib=$work/libunjwprobe.so ;;
    Darwin) platform=darwin; lib=$work/libunjwprobe.dylib ;;
    *) echo 'Requires a Linux or macOS test host'; exit 77 ;;
esac
python3 tools/audit-jni.py "$jdk/include/jni.h" --emit "$work/jni-slots.h"
cc -shared -fPIC -DUNJW_CHECK_JNI_TABLES -I"$work" -I"$jdk/include" -I"$jdk/include/$platform" tests/fixtures/native-calls.c -o "$lib"
cp "$lib" "$lib.arena"
javac --release 25 -d "$work/classes" tests/fixtures/Native{Calls,AccessMode}Probe.java
jar cfe "$work/probe.jar" NativeCallsProbe -C "$work/classes" NativeCallsProbe.class
jar cfe "$work/modes.jar" NativeAccessModeProbe -C "$work/classes" NativeAccessModeProbe.class
if [[ ${1:-} == --disabled ]]; then
    "$cli" run --enable-native-access=ALL-UNNAMED -Djava.library.path="$work" "$work/modes.jar" -- disabled "$lib" >"$work/out"
    printf 'unresolved\nJNI unavailable\nFFM unavailable\nreflection unavailable\n' | diff -u - "$work/out"
    echo 'PASS native access excluded from default build'
    exit
fi
modes=(enabled deny warn allow)
if [[ $# != 0 ]]; then modes=("$@"); fi
compare() {
    local jar=$1 side count warnings=0
    if [[ $mode == warn ]]; then warnings=1; fi
    shift
    java "${flags[@]}" -jar "$jar" "$@" >"$work/expected" 2>"$work/reference.err"
    "$cli" run "${flags[@]}" "$jar" -- "$@" "${extra[@]}" >"$work/actual" 2>"$work/actual.err" ||
        { cat "$work/actual" "$work/actual.err"; exit 1; }
    diff -u "$work/expected" "$work/actual"
    for side in reference actual; do
        count=$(grep -c 'WARNING: A restricted method' "$work/$side.err" || true)
        if [[ $count != "$warnings" ]]; then
            echo "$mode ${jar##*/} ($side): expected $warnings restricted method warnings, got $count" >&2
            cat "$work/$side.err" >&2
            exit 1
        fi
    done
}
for mode in "${modes[@]}"; do
    archive="$work/modes.jar"
    extra=()
    flags=("-Djava.library.path=$work")
    case $mode in
        enabled) archive="$work/probe.jar"; extra=(unjw-checks); flags+=(--enable-native-access=ALL-UNNAMED) ;;
        warn) ;;
        allow|deny) flags+=("--illegal-native-access=$mode") ;;
        *) echo "Unknown test mode $mode" >&2; exit 2 ;;
    esac
    compare "$archive" "$mode" "$lib"
    echo "PASS JNI and FFM ($mode)"
    if [[ ! -f "$work/loader.jar" ]]; then
        javac --release 8 -Xlint:-options -d "$work/loader" tests/fixtures/NativeLoaderProbe.java
        mv "$work/loader/NativeLoaderProbe\$Child.class" "$work/loader/Child.bin"
        mv "$work/loader/NativeLoaderProbe\$Denied.class" "$work/loader/Denied.bin"
        javac --release 25 -d "$work/loader" tests/fixtures/NativeLoaderLookup.java
        mv "$work/loader/NativeLoaderLookup.class" "$work/loader/Lookup.bin"
        jar cfe "$work/loader.jar" NativeLoaderProbe -C "$work/loader" .
    fi
    extra=()
    compare "$work/loader.jar" "$lib" "$mode"
    echo "PASS NativeLoaderProbe ($mode)"
    if [[ $mode == enabled ]]; then
        cc -shared -fPIC -I"$jdk/include" -I"$jdk/include/$platform" \
            tests/fixtures/native-lifecycle.c -o "$work/lifecycle.so"
        javac --release 25 -d "$work/gc" tests/fixtures/NativeLoaderGcProbe.java
        mv "$work/gc/NativeLoaderGcProbe\$Use.class" "$work/gc/Use.bin"
        jar cfe "$work/gc.jar" NativeLoaderGcProbe -C "$work/gc" .
        compare "$work/gc.jar" "$work/lifecycle.so"
        printf 'retained true\ncollected true\nhooks 11\n' | diff -u - "$work/actual"
        echo 'PASS NativeLoaderGcProbe'
    fi
done
