#!/usr/bin/env bash
# Pass individual fixture names to restrict this to a particular JNDI surface.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then
    set -- JndiLdapProbe RdnHexProbe JndiNameProbe JndiBoundaryProbe JndiResolutionProbe JndiContextProbe JndiReferenceProbe JndiProviderProbe JndiFactoryProbe JndiLoaderCacheProbe \
        JndiDirectoryProbe InitialDirContextProbe JndiEventProbe
fi
for probe in "$@"; do
    javac -encoding UTF-8 --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
    "${UNJW_REFERENCE_JAVA:-java}" -jar "$work/$probe.jar" > "$work/expected"
    "$cli" wasm --java-version "${UNJW_JAVA_VERSION:-25}" "$work/$probe.jar" -o "$work/$probe.wasm"
    "$cli" run "$work/$probe.wasm" > "$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe"
done
