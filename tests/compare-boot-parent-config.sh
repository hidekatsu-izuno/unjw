#!/usr/bin/env bash
# Resolve launcher configuration through the parent loader before the child path.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work"/{root/BOOT-INF/classes,root/plugins,config,settings,bridge,dist}
javac --release 17 -d "$work/root/plugins" tests/fixtures/boot/PropertiesProbe.java
cd "$work"
(cd root && jar xf "$loader")
echo 'loader.args=child' >root/BOOT-INF/classes/loader.properties
printf 'Class-Path: config.jar app.jar\n' >bridge.mf
jar cfm dist/bridge.jar bridge.mf -C bridge .
config() {
    printf 'loader.path=plugins/\nloader.main=PropertiesProbe$Override\nloader.args=%s\n' "$2" >"$1"
}
config config/loader.properties transitive
config settings/loader.properties directory
config settings/custom.properties explicit
jar cf dist/config.jar -C config .
compare() {
    local scenario=$1 path=$2
    cat >app.mf <<MANIFEST
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: PropertiesProbe
Class-Path: $path
${3:-}
MANIFEST
    jar c0fm dist/app.jar app.mf -C root .
    "$reference" -jar dist/app.jar tail >expected
    grep -Fxq "[$scenario]" expected
    "$cli" run --java-version "$version" dist/app.jar -- tail >direct
    diff -u expected direct
    "$cli" wasm --java-version "$version" dist/app.jar -o app.wasm
    mv dist hidden
    mv settings hidden-settings
    "$cli" run app.wasm -- tail >actual
    diff -u expected actual
    mv hidden-settings settings
    mv hidden dist
    echo "PASS PropertiesLauncher parent configuration $scenario (Java $version)"
}
compare transitive 'bridge.jar ../settings/'
compare directory '../settings/ bridge.jar'
compare explicit 'bridge.jar ../settings/' 'Loader-Config-Location: classpath:/custom.properties'
config root/loader.properties root
compare root 'bridge.jar ../settings/'
