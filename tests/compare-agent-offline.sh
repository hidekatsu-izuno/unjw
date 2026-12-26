#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# Run with a JDK at least as recent as the highest requested class-file
# release. JaCoCo and ASM are read from the local Maven cache.
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
repo=$(realpath "${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}")
version=0.8.16
asm=9.11.1
runtime="$repo/org/jacoco/org.jacoco.agent/$version/org.jacoco.agent-$version-runtime.jar"
cp="$repo/org/jacoco/org.jacoco.core/$version/org.jacoco.core-$version.jar"
for name in asm asm-commons asm-tree; do
    cp="$cp:$repo/org/ow2/asm/$name/$asm/$name-$asm.jar"
done
IFS=: read -ra libraries <<< "$cp"
for dep in "$runtime" "${libraries[@]}"; do
    if [[ ! -r $dep ]]; then echo "Missing test dependency: $dep" >&2; exit 1; fi
done
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
src=tests/fixtures/agent-offline
javac --release 17 -cp "$cp" -d "$work/tool" "$src/OfflineTool.java"
cp="$work/tool:$cp"
if (( $# == 0 )); then set -- 25; fi
for release in "$@"; do
    mkdir -p "$work/$release/classes"
    javac --release "$release" -Xlint:-options -cp "$runtime" -d "$work/$release/classes" "$src/OfflineProbe.java"
    (
        cd "$work/$release"
        mv classes/Branches.class original.class
        java -cp "$cp" OfflineTool instrument original.class classes/Branches.class
        cp "$runtime" runtime.jar
        printf 'Main-Class: OfflineProbe\nClass-Path: runtime.jar\n' > manifest
        jar cfm app.jar manifest -C classes .
        mkdir output
        java -jar app.jar "$PWD/reference.exec" >reference 2>reference.err
        if [[ -s reference.err ]]; then cat reference.err >&2; exit 1; fi
        java -cp "$cp" OfflineTool read reference reference.exec >expected
        "$cli" wasm --java-version "$release" app.jar -o app.wasm
        mv app.jar app.saved
        mv runtime.jar runtime.saved
        "$cli" run --allow-dir "$PWD/output::/data" app.wasm -- /data/guest.exec >guest 2>guest.err || { cat guest.err >&2; exit 1; }
        if [[ -s guest.err ]]; then cat guest.err >&2; exit 1; fi
        java -cp "$cp" OfflineTool read guest output/guest.exec >actual
        diff -u expected actual
        echo "PASS JaCoCo $version offline branch coverage (Java $release)"
    )
done
