#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 11 -d "$work/classes" tests/fixtures/agent-classes/*.java
if (( $# )); then loader=$(realpath "$1"); fi
javac --release 11 -cp "$work/classes" -d "$work/first" tests/fixtures/agent-classes/first/*.java
javac --release 11 -cp "$work/first:$work/classes" -d "$work/second" tests/fixtures/agent-classes/second/RuntimeOnly.java
cd "$work"
mv first/RuntimeBase.class classes/base.bin
mv first/RuntimeOnly.class classes/runtime.bin
mv second/RuntimeOnly.class classes/alternate.bin
compare() {
    local archive=$1
    "$java" -jar "$archive" >expected
    "$cli" wasm --java-version "$version" "$archive" -o app.wasm
    mv "$archive" original.saved
    "$cli" run app.wasm >actual
    diff -u expected actual
    echo "PASS AgentClassesProbe ($archive, Java $version)"
}
printf 'Manifest-Version: 1.0\nMain-Class: AgentClassesProbe\nLauncher-Agent-Class: InventoryAgent\n\n' >app.mf
jar cfm app.jar app.mf -C classes .
compare app.jar
if (( $# )); then
    jar xf "$loader"
    prefix=org.springframework.boot.loader
    if [[ -f org/springframework/boot/loader/launch/JarLauncher.class ]]; then prefix+=.launch; fi
    mv classes/InventoryAgent.class .
    for layout in BOOT-INF WEB-INF; do
        launch=JarLauncher
        ext=jar
        if [[ $layout == WEB-INF ]]; then launch=WarLauncher; ext=war; fi
        mkdir -p "$layout/classes" "$layout/lib"
        cp classes/{AgentClassesProbe,DelegatingLoader}.class classes/SizeProbe*.class classes/*.bin "$layout/classes"
        jar cf "$layout/lib/types.jar" -C classes Delayed.class -C classes ParentType.class -C classes Unused.class -C classes ArchiveBase.class
        printf 'Manifest-Version: 1.0\nMain-Class: %s.%s\nStart-Class: AgentClassesProbe\nLauncher-Agent-Class: InventoryAgent\n\n' "$prefix" "$launch" >app.mf
        jar c0fm "boot.$ext" app.mf org META-INF InventoryAgent.class "$layout"
        compare "boot.$ext"
    done
fi
