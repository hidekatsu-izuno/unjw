#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work/classes" tests/fixtures/ModuleAccessTransfer.java
cd "$work"
mv 'classes/accessprobe/ModuleAccessTransfer$Reader.class' classes/reader.bin
mkdir modules
for mode in classpath named; do
    path=()
    launch=(-jar app.jar)
    target=ALL-UNNAMED
    if [[ $mode == named ]]; then
        echo 'module probe { uses java.lang.Runnable; exports accessprobe.api; opens accessprobe.internal to java.base; }' >module-info.java
        echo 'package accessprobe.api; public class Api {}' >Api.java
        echo 'package accessprobe.internal; public class Hidden {}' >Hidden.java
        javac --release 11 -d classes module-info.java Api.java Hidden.java
        path=(--module-path modules)
        launch=(--module-path app.jar -m probe)
        target=probe
    fi
    jar cfe app.jar accessprobe.ModuleAccessTransfer -C classes .
    flags=(--add-reads "java.base=$target" --add-exports "java.base/jdk.internal.misc=$target"
           --add-opens "java.base/java.util=$target")
    "$reference" "${flags[@]}" "${launch[@]}" >expected
    "$cli" wasm --java-version "$version" "${path[@]}" "${flags[@]}" app.jar -o app.wasm
    mv app.jar "$mode.jar"
    "$cli" run app.wasm >actual
    diff -u expected actual
    echo "PASS module access from defined class ($mode, Java $version)"
done
