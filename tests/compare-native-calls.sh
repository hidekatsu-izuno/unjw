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
cc -shared -fPIC -I"$jdk/include" -I"$jdk/include/$platform" tests/fixtures/native-calls.c -o "$lib"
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
for mode in "${modes[@]}"; do
    archive="$work/modes.jar"
    flags=("-Djava.library.path=$work")
    case $mode in
        enabled) archive="$work/probe.jar"; flags+=(--enable-native-access=ALL-UNNAMED) ;;
        warn) ;;
        allow|deny) flags+=("--illegal-native-access=$mode") ;;
        *) echo "Unknown test mode $mode" >&2; exit 2 ;;
    esac
    java "${flags[@]}" -jar "$archive" "$mode" "$lib" >"$work/expected" 2>"$work/reference.err"
    "$cli" run "${flags[@]}" "$archive" -- "$mode" "$lib" >"$work/actual" 2>"$work/actual.err" ||
        { cat "$work/actual" "$work/actual.err"; exit 1; }
    diff -u "$work/expected" "$work/actual"
    for side in reference actual; do
        count=$(grep -c 'WARNING: A restricted method' "$work/$side.err" || true)
        if [[ $mode == warn ]]; then test "$count" = 1; else test "$count" = 0; fi
    done
    echo "PASS JNI and FFM ($mode)"
done
