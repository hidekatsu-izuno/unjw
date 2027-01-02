#!/usr/bin/env bash
# With no arguments, run only the current release. Pass 8 11 17 21 25 for all targets.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    probes=(ScriptContextProbe ScriptEngineProbe)
    for probe in "${probes[@]}"; do
        classes="$work/$release/$probe"
        javac --release "$release" -d "$classes" "tests/fixtures/$probe.java"
        if [[ "$probe" == ScriptEngineProbe ]]; then
            mkdir -p "$classes/META-INF/services"
            echo 'ScriptEngineProbe$Factory' > "$classes/META-INF/services/javax.script.ScriptEngineFactory"
        fi
        jar cfe "$work/app.jar" "$probe" -C "$classes" .
        "$java" -jar "$work/app.jar" >"$work/expected"
        "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/$probe.wasm"
        "$cli" run "$work/$probe.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $release)"
    done
done
