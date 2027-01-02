#!/usr/bin/env bash
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root="$work/root"
classes="$root/BOOT-INF/classes"
mkdir -p "$classes"
(cd "$root" && jar xf "$loader")
javac --release 17 -d "$classes" tests/fixtures/boot/BootWrapperProbe.java
printf 'Z' >"$classes/wrapper.bin"
cat >"$work/manifest" <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: BootWrapperProbe
Loader-ClassLoader: EmptyWrapper
MANIFEST
for mode in manifest properties override; do
    options=()
    case "$mode" in
        properties) printf '%s\n' 'wrapper.name=UrlWrapper' 'loader.classLoader=${wrapper.name}' >"$classes/loader.properties" ;;
        override) options=(-Dloader.classLoader=ParentWrapper) ;;
    esac
    jar c0fm "$work/app.jar" "$work/manifest" -C "$root" .
    (cd "$work" && "$java" "${options[@]}" -jar app.jar tail) >"$work/ref"
    "$cli" wasm --java-version "$version" "${options[@]}" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/$mode.jar"
    "$cli" run "$work/app.wasm" -- tail >"$work/out" || { cat "$work/ref" "$work/out"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS BootWrapperProbe $mode (Java $version)"
done
