#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export LC_ALL=C.UTF-8
cli=target/debug/unjw
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/StartupEncodingProbe.java
jar cfe "$work/app.jar" StartupEncodingProbe -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    modes=(default latin1 compat unsupported encoder decoder)
    for mode in "${modes[@]}"; do
        opts=()
        args=()
        case $mode in
            latin1) opts=(-Dfile.encoding=ISO-8859-1 -Dnative.encoding=ASCII -Dsun.jnu.encoding=ASCII) ;;
            compat) opts=(-Dfile.encoding=COMPAT) ;;
            unsupported) opts=(-Dfile.encoding=notfound) ;;
            encoder|decoder) args=("$mode") ;;
        esac
        "$java" "${opts[@]}" -jar "$work/app.jar" "${args[@]}" >"$work/ref"
        "$cli" run "${opts[@]}" "$work/app.wasm" -- "${args[@]}" >"$work/out"
        diff -u "$work/ref" "$work/out"
        echo "PASS startup encoding ($mode, Java $version)"
    done
done
