#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probes=(ProxyCacheFieldProbe ProxyExecutableReflectionProbe ProxyMethodWriteProbe ProxyPrivateMembersProbe)
case ${1:-} in
    --lookup) probes=(ProxyPrivateMembersProbe); shift ;;
    --write) probes=(ProxyMethodWriteProbe); shift ;;
    --linked) probes=(ProxyCacheFieldProbe); shift ;;
    --runtime) probes=(ProxyExecutableReflectionProbe); shift ;;
esac
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for probe in "${probes[@]}"; do
    javac --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    if [[ $probe == ProxyExecutableReflectionProbe ]]; then
        mv "$work/$probe/$probe\$Contract.class" "$work/$probe/proxy-executable-contract.bin"
    fi
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    for java in "$@"; do
        version=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
        "$java" -jar "$work/app.jar" >"$work/expected"
        "$java" -Xshare:off -jar "$work/app.jar" >"$work/unshared"
        diff -u "$work/expected" "$work/unshared"
        if [[ $probe == ProxyMethodWriteProbe && ( $version == 8 || $version == 11 ) ]]; then
            printf 'changed second\nrestored first\n' | diff -u - "$work/expected"
            printf 'read-only first\nrestored first\n' >"$work/expected"
        fi
        "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run "$work/app.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
    done
done
