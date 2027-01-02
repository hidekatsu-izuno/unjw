#!/usr/bin/env bash
# No provider implementation is installed on the reference classpath.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_VALIDATION_API:-$repo/jakarta/validation/jakarta.validation-api/3.1.1/jakarta.validation-api-3.1.1.jar}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=ValidationSpiProbe
javac --release 17 -cp "$api" -d "$work/classes" "tests/fixtures/$probe.java"
for mode in resolver service; do
    args=()
    if [[ $mode == service ]]; then
        mkdir -p "$work/classes/META-INF/services"
        echo 'ValidationSpiProbe$Provider' >"$work/classes/META-INF/services/jakarta.validation.spi.ValidationProvider"
        args=(service)
    fi
    jar cfe "$work/$mode.jar" "$probe" -C "$work/classes" .
    "${UNJW_REFERENCE_JAVA:-java}" -cp "$api:$work/$mode.jar" "$probe" "${args[@]}" >"$work/expected"
    "$cli" wasm --java-version 17 "$work/$mode.jar" -o "$work/$mode.wasm"
    "$cli" run "$work/$mode.wasm" -- "${args[@]}" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe ($mode)"
done
