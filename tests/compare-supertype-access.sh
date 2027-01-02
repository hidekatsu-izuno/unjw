#!/usr/bin/env bash
# Compile with public supertypes, then change class visibility or module exports.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp tests/fixtures/SupertypeAccessProbe.java "$work"
cd "$work"
echo 'package api; public class Base { public static int value = 42; }' >Base.java
echo 'package api; public interface Face {}' >Face.java
javac --release 8 -Xlint:-options -d classes Base.java Face.java SupertypeAccessProbe.java
echo 'package api; class Base { public static int value = 42; }' >Base.java
echo 'package api; interface Face {}' >Face.java
javac --release 8 -Xlint:-options -d hidden Base.java Face.java
args=(Child Implementation Subinterface)
compare() {
    local mode=$1 main=$2 expected=0 actual=0
    local path=() launch=(-jar app.jar)
    if [[ $mode == classpath ]]; then
        jar cfe app.jar "app.$main" -C classes app -C hidden api
    else
        jar cfe app.jar "app.$main" -C classes app -C classes module-info.class
        path=(--module-path api.jar)
        launch=(--module-path app.jar:api.jar -m app.main)
        if [[ $mode == exported ]]; then
            path+=(--add-exports api.lib/api=app.main)
            launch=(--add-exports api.lib/api=app.main "${launch[@]}")
        fi
    fi
    "$java" "${launch[@]}" "${args[@]}" >jdk.out 2>jdk.err || expected=$?
    "$cli" wasm --java-version "$version" "${path[@]}" app.jar -o app.wasm
    "$cli" run app.wasm -- "${args[@]}" >wc.out 2>wc.err || actual=$?
    diff -u jdk.out wc.out
    diff -u jdk.err wc.err
    [[ $expected == "$actual" ]] || { echo "exit $actual, expected $expected" >&2; exit 1; }
    echo "PASS $mode $main (Java $version)"
}
compare classpath SupertypeAccessProbe
compare classpath Child
if ((version >= 11)); then
    echo 'module api.lib {}' >module-info.java
    javac --release 11 -d lib module-info.java
    jar cf api.jar -C lib module-info.class -C classes api
    echo 'module app.main { requires api.lib; }' >module-info.java
    javac --release 11 --module-path api.jar -d classes module-info.java
    compare unexported SupertypeAccessProbe
    compare unexported Implementation
    compare exported SupertypeAccessProbe
    jar cf api.jar -C lib module-info.class -C hidden api
    compare hidden SupertypeAccessProbe
fi
