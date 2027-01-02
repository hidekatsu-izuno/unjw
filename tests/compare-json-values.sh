#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
probe=JsonValuesProbe
case ${1:-} in
    "") ;;
    --collectors) probe=JsonCollectorsProbe ;;
    --config) probe=JsonNamespaceProbe ;;
    --parser) probe=JsonParserProbe ;;
    *) echo "usage: $0 [--collectors|--config|--parser]" >&2; exit 2 ;;
esac
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [[ $probe == JsonParserProbe ]]; then
    # currentEvent() and the stream probes use Jakarta JSON-P 2.1.
    api="$repo/jakarta/json/jakarta.json-api/2.1.3/jakarta.json-api-2.1.3.jar"
    provider="$repo/org/eclipse/parsson/parsson/1.1.7/parsson-1.1.7.jar"
    for parser in JsonParserProbe JsonParserStreamProbe; do
        javac --release 17 -encoding UTF-8 -cp "$api" -d "$work/$parser" "tests/fixtures/$parser.java"
        jar cfe "$work/app.jar" "$parser" -C "$work/$parser" .
        java -cp "$work/app.jar:$api:$provider" "$parser" >"$work/reference"
        "$cli" run "$work/app.jar" >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        echo "PASS $parser (jakarta)"
    done
    exit 0
fi
if [[ $probe == JsonNamespaceProbe ]]; then
    # JSON-P configuration strings are looked up at runtime, including inlined keys.
    api="$repo/jakarta/json/jakarta.json-api/2.1.3/jakarta.json-api-2.1.3.jar"
    javac --release 17 -cp "$api" -d "$work/config" tests/fixtures/JsonNamespaceProbe.java
    jar cfe "$work/config.jar" JsonNamespaceProbe -C "$work/config" .
    config_cp="$work/config.jar:$api:$repo/org/eclipse/parsson/parsson/1.1.7/parsson-1.1.7.jar"
    java -cp "$config_cp" JsonNamespaceProbe jakarta >"$work/expected"
    "$cli" wasm "$work/config.jar" -o "$work/config.wasm"
    for ns in jakarta javax; do
        "$cli" run "$work/config.wasm" -- "$ns" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
    done
    java -cp "$config_cp" JsonNamespaceProbe javax >"$work/expected"
    "$cli" run --disable-javax-to-jakarta "$work/config.jar" -- javax >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo 'PASS JsonNamespaceProbe (legacy, modern, precedence and disabled)'
    exit 0
fi
for ns in jakarta javax; do
    if [[ $ns == jakarta ]]; then
        cp="$repo/jakarta/json/jakarta.json-api/2.1.3/jakarta.json-api-2.1.3.jar"
        cp+=":$repo/org/eclipse/parsson/parsson/1.1.7/parsson-1.1.7.jar"
    else
        cp=${UNJW_JAVAX_JSON:-$repo/org/glassfish/javax.json/1.1.4/javax.json-1.1.4.jar}
    fi
    sed "s/^import jakarta\\./import $ns./" "tests/fixtures/$probe.java" >"$work/$probe.java"
    javac --release 17 -cp "$cp" -d "$work/$ns" "$work/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$ns" .
    java -cp "$work/app.jar:$cp" $probe >"$work/reference"
    "$cli" run "$work/app.jar" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS $probe ($ns)"
done
