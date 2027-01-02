#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
compare_probe() {
    local level=$1 probe=$2 dir="$work/$2"
    mkdir -p "$dir/classes"
    javac --release "$level" -Xlint:-options -d "$dir/classes" "tests/fixtures/$probe.java"
    jar cfe "$dir/probe.jar" "$probe" -C "$dir/classes" .
    "$java" -jar "$dir/probe.jar" >"$dir/expected"
    "$cli" wasm --java-version "$release" "$dir/probe.jar" -o "$dir/probe.wasm"
    mv "$dir/probe.jar" "$dir/original.jar"
    "$cli" run "$dir/probe.wasm" >"$dir/actual"
    diff -u "$dir/expected" "$dir/actual"
    if [[ $probe == SplittableRandomProbe ]]; then
        "$java" -Djava.util.secureRandomSeed=true -jar "$dir/original.jar" >"$dir/secure"
        "$cli" run -Djava.util.secureRandomSeed=true "$dir/probe.wasm" >"$dir/actual"
        diff -u "$dir/secure" "$dir/actual"
        echo "PASS $probe (secure seed, Java $release)"
    fi
    echo "PASS $probe (Java $release)"
}
compare_probe 8 SplittableRandomProbe
if ((release >= 11)); then compare_probe 11 SplittableBytesProbe; fi
if ((release >= 17)); then compare_probe 17 SplittableGeneratorProbe; fi
