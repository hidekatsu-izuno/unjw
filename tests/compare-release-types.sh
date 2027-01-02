#!/usr/bin/env bash
# A Java 8 classfile using signatures and constants introduced in later releases.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac -source 8 -target 8 -Xlint:-options -d "$work/classes" tests/fixtures/{ReleaseTypesProbe,HttpReleaseProbe}.java
compare() {
    local entry=$1 since=$2 expected=0 actual=0
    jar cfe "$work/app.jar" "$entry" -C "$work/classes" .
    "$java" -jar "$work/app.jar" >"$work/jdk" 2>"$work/jdk.err" || expected=$?
    if (( version < since )); then
        [[ $expected == 1 && ! -s $work/jdk ]]
        if [[ $entry == *ImplementsNewApi && $version == 8 ]]; then
            grep -q 'Could not find or load main class' "$work/jdk.err"
        else
            grep -q NoClassDefFoundError "$work/jdk.err"
        fi
    else
        [[ $expected == 0 && -s $work/jdk ]]
    fi
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/saved.jar"
    "$cli" run "$work/app.wasm" >"$work/wc" 2>"$work/wc.err" || actual=$?
    diff -u "$work/jdk" "$work/wc"
    diff -u "$work/jdk.err" "$work/wc.err"
    [[ $expected == "$actual" ]]
    echo "PASS $entry (Java $version)"
}
compare HttpReleaseProbe 8
if [[ ${1:-} == --http ]]; then exit 0; fi
compare ReleaseTypesProbe 8
compare 'ReleaseTypesProbe$Checksum' 9
compare 'ReleaseTypesProbe$Hex' 17
compare 'ReleaseTypesProbe$Sequenced' 21
compare 'ReleaseTypesProbe$ClassApi' 24
compare 'ReleaseTypesProbe$ImplementsNewApi' 21
