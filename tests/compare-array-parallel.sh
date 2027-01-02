#!/usr/bin/env bash
# Compare deterministic results. Report scheduling, rounding and partial
# updates separately because these depend on the decomposition and timing.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ArrayParallelProbe.java
jar cfe "$work/probe.jar" ArrayParallelProbe -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
    "$cli" run "$work/probe.wasm" >"$work/guest"
    timeout 30s "$cli" run "$work/probe.wasm" -- guest sortFailure >"$work/guest-failure"
    grep '^result ' "$work/guest" >"$work/actual"
    for parallelism in 1 2; do
        "$java" -Djava.util.concurrent.ForkJoinPool.common.parallelism=$parallelism \
            -jar "$work/probe.jar" reference >"$work/reference"
        grep '^result ' "$work/reference" >"$work/expected"
        diff -u "$work/expected" "$work/actual"
        echo "Java $version (JDK parallelism $parallelism / unjw)"
        paste "$work/reference" "$work/guest"
        # Some reference VMs stop making progress after a comparator throws.
        # Keep the diagnostic separate and never accept a timeout in the guest.
        if timeout 5s "$java" -Djava.util.concurrent.ForkJoinPool.common.parallelism=$parallelism \
                -jar "$work/probe.jar" reference sortFailure >"$work/ref-failure"; then
            paste "$work/ref-failure" "$work/guest-failure"
        else
            status=$?
            if [[ $status != 124 ]] || ! grep -qx 'starting comparator failure' "$work/ref-failure"; then
                exit "$status"
            fi
            echo "OpenJDK comparator failure timed out (5s)"
            cat "$work/guest-failure"
        fi
    done
done
