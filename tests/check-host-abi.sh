#!/usr/bin/env bash
# Run through tools/low-load. Never regenerate the archived input in place.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
fixture=$PWD/tests/fixtures/host-abi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
case ${1:-cli} in
    cli|native) ;;
    *) echo "usage: $0 [cli|native]" >&2; exit 2 ;;
esac
cd "$work"
export XDG_CACHE_HOME=$work/cache
javac --release 8 -Xlint:-options -d . "$fixture/ArchiveV1.java"
jar cfe current.jar ArchiveV1 ArchiveV1.class
"$cli" wasm --java-version 8 current.jar
cp "$fixture/ArchiveV1.wasm" archived.wasm
printf 'ABCxyz\n' >expected
check() {
    "$@" xyz >actual
    cmp expected actual
    local status=0
    "$@" xyz exit >actual || status=$?
    test "$status" = 37
    cmp expected actual
}
for input in archived current; do
    grep -aqF text-decode-known-legacy-utf16 "$input.wasm"
    check "$cli" run "$input.wasm" --
    if [[ ${1:-cli} == native ]]; then
        "$cli" native "$input.wasm" -o "$work/$input"
        check "./$input"
    fi
    echo "PASS $input (${1:-cli})"
done
