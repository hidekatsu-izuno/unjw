#!/usr/bin/env bash
# Compare Linux per-thread CPU accounting and local network interface snapshots.
# The interface probe inspects addresses assigned to this host without connecting.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) != Linux ]]; then
    echo 'SKIP Linux CPU clocks required'
    exit 0
fi
cli=target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- java; fi
for probe in ThreadCpuTimeProbe NetworkInterfaceArchiveProbe; do
    javac --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/probe.jar" "$probe" -C "$work/$probe" .
    for java in "$@"; do
        release=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
        "$java" -jar "$work/probe.jar" >"$work/reference"
        "$cli" run --java-version "$release" --allow-dir "" "$work/probe.jar" >"$work/actual"
        # Avoid printing local interface addresses in CI output.
        if [[ $probe == NetworkInterfaceArchiveProbe ]]; then
            cmp "$work/reference" "$work/actual"
            "$java" -Djava.net.preferIPv4Stack=true -jar "$work/probe.jar" >"$work/reference"
            "$cli" run --java-version "$release" --allow-dir "" -Djava.net.preferIPv4Stack=true "$work/probe.jar" >"$work/actual"
            cmp "$work/reference" "$work/actual"
        else
            diff -u "$work/reference" "$work/actual"
        fi
        echo "PASS $probe (Java $release)"
    done
done
