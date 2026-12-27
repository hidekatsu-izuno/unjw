#!/usr/bin/env bash
# Keep runtime definitions out of the linked hierarchy.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=${UNJW_JAVA_VERSION:-25}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
compare() {
    local probe=$1 main=$2 resource=$3
    if [[ -n ${filter:-} && $filter != "$probe" ]]; then return; fi
    local classes="$work/$probe"
    local sources=("tests/fixtures/$probe.java")
    if [[ $probe == DefinedAccessProbe ]]; then
        sources+=(tests/fixtures/SpecialBase.java)
    fi
    javac --release 17 -d "$classes" "${sources[@]}"
    mv "$classes/${main//.//}\$Body.class" "$classes/$resource"
    if [[ -n ${4:-} ]]; then
        mv "$classes/${main//.//}\$Child.class" "$classes/$4"
    fi
    if [[ -n ${5:-} ]]; then
        mv "$classes/${main//.//}\$Intermediate.class" "$classes/$5"
    fi
    if [[ $probe == DefinedInterfaceProbe ]]; then
        for type in Root Left Right Diamond; do
            mv "$classes/${main//.//}\$$type.class" "$classes/$type.bin"
        done
    fi
    jar cfe "$work/app.jar" "$main" -C "$classes" .
    local reference=$java
    if [[ $probe == DefinedCallbackArrayProbe && $version -lt 25 ]]; then
        # Earlier JDKs fail when invoking a lambda owned by a hidden class.
        reference=${UNJW_REFERENCE_JAVA_25:-java}
    fi
    "$reference" -jar "$work/app.jar" >"$work/ref"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    if [[ $probe == SharedBuiltinStateProbe ]]; then
        grep -aFq 'unjw.virtual-dispatch' "$work/app.wasm"
    fi
    echo "$probe (Java $version) $(wc -c <"$work/app.wasm") bytes"
    "$cli" run "$work/app.wasm" >"$work/actual" || {
        diff -u "$work/ref" "$work/actual" || true
        exit 1
    }
    diff -u "$work/ref" "$work/actual"
    echo "PASS $probe"
}
filter=${1:-}
case "$filter" in
    ""|DefinedLookupScopeProbe|DefinedSpecialProbe|DefinedInterfaceProbe|DefinedAccessProbe|DefinedCallbackArrayProbe|DefinedCollectionViewProbe|DefinedIdentityHashProbe|SharedBuiltinStateProbe) ;;
    *) echo "Unknown probe: $filter" >&2; exit 2 ;;
esac
compare DefinedLookupScopeProbe DefinedLookupScopeProbe lookup.bin
compare DefinedSpecialProbe DefinedSpecialProbe special.bin child.bin intermediate.bin
compare DefinedInterfaceProbe DefinedInterfaceProbe Body.bin
compare DefinedAccessProbe special.DefinedAccessProbe body.bin loader.bin
compare DefinedCallbackArrayProbe DefinedCallbackArrayProbe callback-body.bin
compare DefinedCollectionViewProbe DefinedCollectionViewProbe view-body.bin
compare DefinedIdentityHashProbe DefinedIdentityHashProbe hash-body.bin
compare SharedBuiltinStateProbe imagestate.SharedBuiltinStateProbe state-body.bin
