#!/usr/bin/env bash
set -euo pipefail
loader=
if [[ ${1:-} == --boot ]]; then
    loader=$(realpath "${2:?supply spring-boot-loader.jar}")
    shift 2
fi
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
probes=(HeadlessClipProbe HeadlessStrokeProbe GraphicsClipTransformProbe GraphicsFractionalProbe GraphicsPathProbe)
if [[ -n "$loader" ]]; then
    probes=(GraphicsClipTransformProbe GraphicsFractionalProbe GraphicsPathProbe)
    (cd "$work" && jar xf "$loader" org)
    launcher=org.springframework.boot.loader
    if [[ -f "$work/org/springframework/boot/loader/launch/JarLauncher.class" ]]; then
        launcher+=.launch
    fi
fi
for probe in "${probes[@]}"; do
    javac --release 8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
    if [[ -n "$loader" ]]; then
        mkdir -p "$work/BOOT-INF/lib" "$work/BOOT-INF/classes"
        mv "$work/$probe.jar" "$work/BOOT-INF/lib/graphics.jar"
        printf 'Main-Class: %s.JarLauncher\nStart-Class: %s\n' "$launcher" "$probe" >"$work/manifest"
        jar c0fm "$work/$probe.jar" "$work/manifest" -C "$work" org -C "$work" BOOT-INF
    fi
    for java in "$@"; do
        version=$("$java" -XshowSettings:properties -version 2>&1 |
            awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
        "$java" -Djava.awt.headless=true -jar "$work/$probe.jar" >"$work/expected"
        "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
        mv "$work/$probe.jar" "$work/saved.jar"
        "$cli" run "$work/$probe.wasm" >"$work/actual"
        mv "$work/saved.jar" "$work/$probe.jar"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
    done
done
