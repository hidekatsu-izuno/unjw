#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work" tests/fixtures/EnvironmentPresenceProbe.java
jar cfe "$work/app.jar" EnvironmentPresenceProbe -C "$work" EnvironmentPresenceProbe.class
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
grep -aq 'system-environment-present' "$work/app.wasm"
for mode in present absent; do
    vars=()
    flags=()
    if [[ $mode == present ]]; then
        vars=('APP_NAME=μ=青🙂' 'EMPTY_SETTING=')
        flags=(--allow-env "${vars[0]}" --allow-env "${vars[1]}")
    fi
    env -u APP_NAME -u EMPTY_SETTING -u OPT_MISS -u UNJW_PROPERTY_sample "${vars[@]}" \
        "$java" -jar "$work/app.jar" APP_NAME >"$work/reference"
    "$cli" run -Dsample=hidden "${flags[@]}" "$work/app.wasm" -- APP_NAME >"$work/actual"
    diff -u "$work/reference" "$work/actual"
done
echo "PASS EnvironmentPresenceProbe (Java $version)"

# Use an isolated reference environment so the probe sees only its inputs.
javac --release 8 -Xlint:-options -d "$work" tests/fixtures/SystemEnvironmentProbe.java
jar cfe "$work/map.jar" SystemEnvironmentProbe -C "$work" SystemEnvironmentProbe.class
"$cli" wasm --java-version "$version" "$work/map.jar" -o "$work/map.wasm"
env -i EXAMPLE_A=one 'EXAMPLE_B=two words' "$(command -v "$java")" -jar "$work/map.jar" >"$work/reference"
"$cli" run --allow-env EXAMPLE_A=one --allow-env 'EXAMPLE_B=two words' -Dsample=hidden "$work/map.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS SystemEnvironmentProbe (Java $version)"
