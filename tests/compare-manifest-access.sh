#!/usr/bin/env bash
# Optional first argument is a Spring Boot 4 loader JAR.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
loader=
if [[ $# -gt 0 ]]; then loader=$(realpath "$1"); fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work/classes" tests/fixtures/ManifestAccessProbe.java
cd "$work"
main=launch.ManifestAccessProbe
printf 'Add-Exports: java.base/jdk.internal.math\nAdd-Opens: java.base/java.nio\n' >dependency.mf
jar cfm dependency.jar dependency.mf
printf 'aDd-ExPoRts: java.base/jdk.internal.misc  java.base/jdk.internal.vm bad no.module/pkg java.base/missing\n' >access.mf
printf 'Add-Opens: java.base/java.util.concurrent.at\n omic java.base/java.io=other\n' >>access.mf
compare() {
    local label=$1 archive=app.jar
    if [[ $label == WarLauncher ]]; then archive=app.war; mv app.jar "$archive"; fi
    shift
    "$reference" "$@" -jar "$archive" >expected
    "$cli" wasm --java-version "$version" "$@" "$archive" -o app.wasm 2>compile.err || { cat compile.err; exit 1; }
    if grep -q 'WARNING:' compile.err; then cat compile.err; exit 1; fi
    mv "$archive" "$label.${archive##*.}"
    "$cli" run app.wasm >actual
    diff -u expected actual
    echo "PASS manifest access $label (Java $version)"
}
printf 'Main-Class: %s\nClass-Path: dependency.jar\n' "$main" >app.mf
jar cfm app.jar app.mf -C classes .
compare dependency
cat access.mf >>app.mf
jar cfm app.jar app.mf -C classes .
compare executable
cp executable.jar app.jar
compare combined --add-opens java.base/java.io=ALL-UNNAMED
echo 'module probe {}' >module-info.java
javac --release 11 -d classes module-info.java
jar --create --file app.jar --manifest access.mf --main-class "$main" -C classes .
"$reference" --module-path app.jar -m probe >expected
mkdir modules
"$cli" wasm --java-version "$version" --module-path modules app.jar -o app.wasm
"$cli" run app.wasm >actual
diff -u expected actual
echo "PASS manifest access named module (Java $version)"
if [[ -n $loader ]]; then
    jar xf "$loader"
    for layout in BOOT-INF WEB-INF; do
        launcher=JarLauncher
        if [[ $layout == WEB-INF ]]; then launcher=WarLauncher; fi
        mkdir -p "$layout/classes"
        cp -r classes/launch "$layout/classes/"
        printf 'Main-Class: org.springframework.boot.loader.launch.%s\nStart-Class: %s\n' "$launcher" "$main" >boot.mf
        cat access.mf >>boot.mf
        jar c0fm app.jar boot.mf org META-INF "$layout"
        compare "$launcher"
    done
fi
