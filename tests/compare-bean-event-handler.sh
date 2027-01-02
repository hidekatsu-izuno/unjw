#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probes=(BeanEventHandlerProbe BeanEventActionProbe BeanEventRuntimeProbe)
case ${1:-} in
    --runtime) probes=(BeanEventRuntimeProbe); shift ;;
    --linked) probes=(BeanEventHandlerProbe BeanEventActionProbe); shift ;;
esac
if (( $# == 0 )); then set -- 25; fi
for probe in "${probes[@]}"; do
    args=()
    if [[ $probe == BeanEventRuntimeProbe ]]; then args=(java.lang.Runnable); fi
    javac --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    java -Djava.awt.headless=true -jar "$work/app.jar" "${args[@]}" > "$work/ref"
    for release in "$@"; do
        target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
        target/debug/unjw run "$work/app.wasm" -- "${args[@]}" > "$work/out" || { cat "$work/out"; exit 1; }
        diff -u "$work/ref" "$work/out"
        echo "PASS $probe (Java $release, $(wc -c < "$work/app.wasm") bytes)"
    done
done
