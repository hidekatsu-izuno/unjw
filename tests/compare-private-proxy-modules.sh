#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
probe=OwnerProbe
release=11
modes=(default reads)
if [[ ${1:-} == --defaults ]]; then
    shift
    probe=DefaultModuleProbe
    release=17
    modes=(default exports)
fi
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
src=tests/fixtures/private-proxy-modules
for module in peer unreadable owner; do
    mkdir -p "$work/src/proxy.$module"
    if [[ $probe == DefaultModuleProbe && $module == owner ]]; then
        cp "$src/owner/module-info.java" "$src/DefaultModuleProbe.java" "$work/src/proxy.owner/"
        cp "$src/HiddenDefault.java" "$work/src/proxy.peer/"
    else
        cp "$src/$module/"*.java "$work/src/proxy.$module/"
    fi
done
javac --release "$release" --module-source-path "$work/src" -d "$work/classes" "$work/src/"*/*.java
mkdir "$work/lib"
for module in peer unreadable; do
    jar cf "$work/lib/$module.jar" -C "$work/classes/proxy.$module" .
done
owner="$work/classes/proxy.owner"
if [[ $probe == OwnerProbe ]]; then
    mv "$owner/proxy/owner/LateLocal.class" "$owner/proxy/owner/LateLocal.bin"
    mkdir -p "$owner/META-INF/native-image/fixture"
    cp "$src/owner/proxy-config.json" "$owner/META-INF/native-image/fixture/"
fi
jar cfe "$work/app.jar" "proxy.owner.$probe" -C "$owner" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ {print $3}')
    if (( version < release )); then continue; fi
    for mode in "${modes[@]}"; do
        flags=(--add-modules proxy.unreadable)
        if [[ $mode == reads ]]; then flags+=(--add-reads proxy.owner=proxy.unreadable); fi
        if [[ $mode == exports ]]; then flags+=(--add-exports proxy.peer/proxy.peer.closed=proxy.owner); fi
        "$java" --module-path "$work/lib:$work/app.jar" "${flags[@]}" -m proxy.owner >"$work/expected"
        "$cli" compile --java-version "$version" --module-path "$work/lib" "${flags[@]}" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run "$work/app.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version, $mode)"
    done
done
