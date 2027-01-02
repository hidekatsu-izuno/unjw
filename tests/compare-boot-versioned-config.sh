#!/usr/bin/env bash
# PropertiesLauncher resolves its classpath configuration through the outer JAR.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root="$work/root"
mkdir -p "$root/BOOT-INF/classes"
(cd "$root" && jar xf "$loader")
javac --release 17 -d "$root/BOOT-INF/classes" tests/fixtures/boot/PropertiesProbe.java
cd "$work"
for release in 9 18 22 26; do
    dir="$root/META-INF/versions/$release"
    mkdir -p "$dir/BOOT-INF/classes"
    for path in loader.properties BOOT-INF/classes/loader.properties settings.properties; do
        printf 'loader.main=PropertiesProbe$Override\nloader.args=%s %s\n' "$path" "$release" >"$dir/$path"
    done
done
compare() {
    local scenario=$1 enabled=$2 selected
    cat >manifest <<MANIFEST
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: PropertiesProbe
Multi-Release: $enabled
${3:-}
MANIFEST
    jar c0fm app.jar manifest -C root .
    "$reference" -jar app.jar tail >expected
    if [[ $enabled == true ]]; then
        # There is deliberately no exact match for any supported Boot target.
        case $version in
            17) selected=9 ;;
            21) selected=18 ;;
            25) selected=22 ;;
            *) echo "Unsupported reference release $version" >&2; exit 1 ;;
        esac
        grep -Fxq "[$selected]" expected
        grep -Fxq override expected
    else
        grep -Fxq '[base]' expected
    fi
    "$cli" wasm --java-version "$version" app.jar -o app.wasm
    mv app.jar "$scenario.jar"
    "$cli" run app.wasm -- tail >actual
    diff -u expected actual
    echo "PASS PropertiesLauncher $scenario (Java $version)"
}
echo 'loader.args=base' >"$root/loader.properties"
compare root-overlay true
compare disabled false
compare explicit true 'Loader-Config-Location: classpath:/settings.properties'
mv "$root/loader.properties" base.properties
for release in 9 18 22 26; do
    mv "$root/META-INF/versions/$release/loader.properties" "$release.properties"
done
compare classes-only true
