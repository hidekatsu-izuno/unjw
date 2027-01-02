#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/downloads"
javac --release 11 -Xlint:-options -d "$work/classes" tests/fixtures/HttpExceptionDetailProbe.java
jar cfe "$work/app.jar" HttpExceptionDetailProbe -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
compare() {
    local scenario=$1
    shift
    local -a flags=()
    if [[ ${1:-} == -D* ]]; then
        flags=("$1")
        shift
    fi
    (cd "$work" && "$java" "${flags[@]}" -jar app.jar "$@") >"$work/ref"
    if (( version >= 25 )) && [[ $scenario == disabled || $scenario == dynamic ]]; then
        grep -qx 'unsupported URI' "$work/ref"
        grep -qx 'URI must not contain a fragment' "$work/ref"
        grep -qx 'download true false' "$work/ref"
    else
        grep -q 'query=second' "$work/ref"
        grep -qx 'download true true' "$work/ref"
    fi
    "$cli" run "${flags[@]}" --allow-dir "$work/downloads::downloads" "$work/app.wasm" -- "$@" >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS HTTP exception details $scenario (Java $version)"
}
compare default
compare disabled -Djdk.includeInExceptions=
compare mixed '-Djdk.includeInExceptions= UserInfo , HOSTinfo '
compare dynamic userInfo
compare non-socket hostInfoExclSocket
