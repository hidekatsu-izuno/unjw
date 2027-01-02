#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/SystemLoaderProbe.java tests/fixtures/SystemLoaderAgent.java
printf 'A' >"$work/classes/data.bin"
printf 'Main-Class: SystemLoaderProbe\n' >"$work/manifest"
if [[ ${UNJW_TEST_LOADER_AGENT:-0} == 1 ]]; then
    echo 'Launcher-Agent-Class: SystemLoaderAgent' >>"$work/manifest"
fi
jar cfm "$work/probe.jar" "$work/manifest" -C "$work/classes" .
option='-Djava.system.class.loader=SystemLoaderProbe$Loader'
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -Xshare:off "$option" -jar "$work/probe.jar" >"$work/expected"
    "$cli" run --java-version "$version" "$option" "$work/probe.jar" >"$work/direct"
    diff -u "$work/expected" "$work/direct"
    "$cli" wasm --java-version "$version" "$option" "$work/probe.jar" -o "$work/probe.wasm"
    mv "$work/probe.jar" "$work/removed.jar"
    "$cli" run "$work/probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    mv "$work/removed.jar" "$work/probe.jar"
    echo "PASS SystemLoaderProbe (Java $version)"
done
if "$cli" wasm --java-version 25 -Djava.system.class.loader=SystemLoaderProbe \
    "$work/probe.jar" -o "$work/bad.wasm" 2>"$work/error"; then
    echo "Accepted a system loader that does not extend ClassLoader" >&2
    exit 1
fi
grep -q 'does not extend java.lang.ClassLoader' "$work/error"
if "$cli" wasm --java-version 25 '-Djava.system.class.loader=SystemLoaderProbe$Child' \
    "$work/probe.jar" -o "$work/bad.wasm" 2>"$work/error"; then
    echo "Accepted a system loader without a ClassLoader constructor" >&2
    exit 1
fi
grep -q 'expected public .*Child(ClassLoader) constructor' "$work/error"
echo 'PASS invalid system loader diagnostics'
