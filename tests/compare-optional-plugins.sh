#!/usr/bin/env bash
# Optional provider names in a plain JAR class path and both executable Boot layouts.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {sub(/^1\./, "", $3); print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [[ ${1:-} == --defined ]]; then
    javac --release 11 -d "$work/app" tests/fixtures/boot/DefinedPluginProbe.java
    mv "$work/app/plugins/LatePlugin.class" "$work/app/plugins/late.bin"
    jar cfe "$work/defined.jar" plugins.DefinedPluginProbe -C "$work/app" .
    "$reference" -jar "$work/defined.jar" >"$work/reference"
    "$cli" wasm --java-version "$version" "$work/defined.jar" -o "$work/defined.wasm"
    "$cli" run "$work/defined.wasm" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS late plugin definition (Java $version)"
    exit 0
fi
main=plugins.OptionalPluginProbe
javac --release 8 -Xlint:-options -d "$work/app" tests/fixtures/boot/OptionalPluginProbe.java
cd "$work"
mkdir lib
for name in First Second; do
    mkdir -p "$name/plugins"
    mv "app/plugins/OptionalPluginProbe\$$name.class" "$name/plugins/"
    printf '%s' "$name" >"$name/plugins/marker.txt"
    jar cf "lib/$name.jar" -C "$name" .
done
compare() {
    local archive=$1
    "$reference" -jar "$archive" >reference
    "$cli" wasm --java-version "$version" "$archive" -o "$archive.wasm"
    if LC_ALL=C grep -aFq 'servlet-request-control' "$archive.wasm"; then
        echo "Optional plugin search linked unrelated constructors" >&2
        return 1
    fi
    mv "$archive" "$archive.removed"
    mv lib removed-lib
    "$cli" run "$archive.wasm" -- >actual
    mv removed-lib lib
    diff -u reference actual
    echo "PASS optional plugins ($archive, Java $version, $(wc -c <"$archive.wasm") bytes)"
}
printf 'Main-Class: %s\nClass-Path: lib/First.jar lib/Second.jar\n' "$main" >manifest
jar cfm plain.jar manifest -C app .
compare plain.jar
if [[ ${1:-} == --plain ]]; then exit 0; fi
if [[ -n ${UNJW_BOOT_LOADER:-} ]]; then
    jar xf "$UNJW_BOOT_LOADER"
else
    repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
    tools="$repo/org/springframework/boot/spring-boot-loader-tools/4.2.0/spring-boot-loader-tools-4.2.0.jar"
    unzip -p "$tools" META-INF/loader/spring-boot-loader.jar >loader.jar
    jar xf loader.jar
fi
for kind in Jar War; do
    if [[ $kind == Jar ]]; then prefix=BOOT-INF; else prefix=WEB-INF; fi
    mkdir "$prefix"
    cp -r app "$prefix/classes"
    cp -r lib "$prefix/lib"
    printf 'Main-Class: org.springframework.boot.loader.launch.%sLauncher\nStart-Class: %s\n' "$kind" "$main" >manifest
    archive="boot.${kind,,}"
    # Reverse the dependency order relative to Class-Path in the plain JAR.
    jar c0fm "$archive" manifest org META-INF "$prefix/classes" "$prefix/lib/Second.jar" "$prefix/lib/First.jar"
    compare "$archive"
done
