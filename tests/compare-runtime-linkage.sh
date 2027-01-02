#!/usr/bin/env bash
# Compare successful application startup followed by failed runtime class loads.
set -euo pipefail
probe=RuntimeLinkageProbe
if [[ ${1:-} == --symbolic ]]; then
    probe=launch.SymbolicLinkageProbe
    shift
fi
loader=${1:+$(realpath "$1")}
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/all" tests/fixtures/LaunchLinkageProbe.java "tests/fixtures/${probe##*.}.java"
cd "$work"
mkdir -p BOOT-INF/classes/launch
cp "all/${probe//.//}.class" "BOOT-INF/classes/${probe//.//}.class"
cp all/launch/{Intermediate,MissingInterface}.class BOOT-INF/classes/launch/
modes=(plain)
if [[ -n $loader ]]; then
    jar xf "$loader"
    prefix=org.springframework.boot.loader
    if [[ -f org/springframework/boot/loader/launch/JarLauncher.class ]]; then prefix+=.launch; fi
    printf 'Main-Class: %s.JarLauncher\nStart-Class: %s\n' "$prefix" "$probe" >manifest
    modes+=(delegated nested)
fi
args=(launch.Intermediate launch.MissingParent launch.MissingInterface launch.Absent)
for mode in "${modes[@]}"; do
    case $mode in
        plain) jar cfe app.jar "$probe" -C BOOT-INF/classes . -C all launch/MissingParent.class ;;
        delegated) jar c0fm app.jar manifest org META-INF BOOT-INF -C all launch/MissingParent.class ;;
        nested)
            cp all/launch/MissingParent.class BOOT-INF/classes/launch/
            jar c0fm app.jar manifest org META-INF BOOT-INF ;;
    esac
    "$java" -jar app.jar "${args[@]}" >expected 2>expected.err
    "$cli" wasm --java-version "$version" app.jar -o app.wasm
    mv app.jar "$mode.jar"
    "$cli" run app.wasm -- "${args[@]}" >actual 2>actual.err
    diff -u expected actual
    diff -u expected.err actual.err
    echo "PASS $probe $mode (Java $version)"
done
