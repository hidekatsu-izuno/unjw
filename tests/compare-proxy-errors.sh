#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probes=(ProxyNullArgumentsProbe ProxyResultErrorsProbe ProxyRejectionProbe ProxyLoaderNameProbe)
defaults=(ProxyDefaultProbe ProxyDefaultArgumentsProbe ProxyDefaultErrorsProbe ProxyDefaultAccessProbe)
case ${1:-} in
    --restricted) probes=(ProxyRestrictedInterfaceProbe); shift ;;
    --access) probes=(ProxyDefaultAccessProbe); shift ;;
    --arguments) shift ;;
    --casts) probes=(ProxyCastProbe); shift ;;
    --loader-name) probes=(ProxyLoaderNameProbe); shift ;;
    --named-casts) probes=(ProxyNamedCastProbe ProxyOverrideCastProbe); shift ;;
    --default-arguments) probes=(ProxyDefaultArgumentsProbe); shift ;;
    --defaults) probes=("${defaults[@]}"); shift ;;
    --returns) probes=(ProxyReturnConflictsProbe); shift ;;
    --loaders) probes=(ProxySignatureVisibilityProbe); shift ;;
    *) probes+=(ProxyCastProbe ProxyNamedCastProbe ProxyOverrideCastProbe "${defaults[@]}" ProxySignatureVisibilityProbe ProxyReturnConflictsProbe ProxyRestrictedInterfaceProbe) ;;
esac
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for probe in "${probes[@]}"; do
    minimum=8
    if [[ $probe == ProxyDefault* ]]; then minimum=17; fi
    if [[ $probe == ProxyDefaultAccessProbe ]]; then
        javac --release "$minimum" -d "$work/$probe" tests/fixtures/proxy-default-access/*.java
    elif [[ $probe == ProxyRestrictedInterfaceProbe ]]; then
        minimum=17
        javac --release "$minimum" -d "$work/$probe" "tests/fixtures/$probe.java"
        mv "$work/$probe/HiddenProxyInterface.class" "$work/$probe/hidden.bin"
    elif [[ $probe == ProxyNamedCastProbe || $probe == ProxyOverrideCastProbe ]]; then
        minimum=11
        javac --release "$minimum" -Xlint:-options -d "$work/$probe" \
            tests/fixtures/ProxyCastProbe.java "tests/fixtures/$probe.java"
    elif [[ $probe == ProxySignatureVisibilityProbe ]]; then
        minimum=11
        javac --release "$minimum" -Xlint:-options -d "$work/$probe" \
            "tests/fixtures/$probe.java" tests/fixtures/ProxySignatureInterface.java
        # Only the test's loader may define these classes.
        for file in "$work/$probe"/{ProxySignatureInterface,ProxySignatureValue,ProxyReturn*}.class; do
            mv "$file" "${file%.class}.bin"
        done
    else
        javac --release "$minimum" -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    fi
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    for java in "$@"; do
        version=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
        if (( version < minimum )); then continue; fi
        "$java" -jar "$work/app.jar" >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run "$work/app.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version, $(wc -c < "$work/app.wasm") bytes)"
    done
done
