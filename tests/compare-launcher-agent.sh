#!/usr/bin/env bash
# Compare startup order and user-visible failures, excluding native libinstrument diagnostics.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
loader=
if (( $# )); then loader=$(realpath "$1"); fi
version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
version=${version#1.}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/LauncherAgentProbe.java
cd "$work"
mkdir app
mv classes/{LauncherAgentProbe,NoMain}.class app/
# This nested manifest must not trigger a second launch.
printf 'Manifest-Version: 1.0\nLauncher-Agent-Class: FailedAgent\n\n' >dependency.mf
jar cfm agents.jar dependency.mf -C classes .
check() {
    local agent=$1 main=$2 diagnostic=${3:-} expected=0 actual=0
    local launch=${4:-} path=app.jar
    if [[ -n "$launch" ]]; then
        if [[ "$launch" == WarLauncher ]]; then path=app.war; fi
        printf 'Manifest-Version: 1.0\nMain-Class: %s.%s\nStart-Class: %s\nLauncher-Agent-Class: %s\n\n' "$prefix" "$launch" "$main" "$agent" >app.mf
        jar c0fm "$path" app.mf org META-INF SimpleAgent.class "$layout"
    else
        printf 'Manifest-Version: 1.0\nMain-Class: %s\nClass-Path: agents.jar\nLauncher-Agent-Class: %s\n\n' "$main" "$agent" >app.mf
        jar cfm "$path" app.mf -C app .
    fi
    "$java" -jar "$path" arg >jdk.out 2>jdk.err || expected=$?
    "$cli" wasm --java-version "$version" "$path" -o app.wasm
    mv agents.jar agents.saved
    mv "$path" app.saved
    "$cli" run app.wasm -- arg >wc.out 2>wc.err || actual=$?
    mv agents.saved agents.jar
    diff -u jdk.out wc.out
    if [[ -n "$diagnostic" ]]; then
        grep -Fq "$diagnostic" jdk.err
        grep -Fq "$diagnostic" wc.err || { cat wc.err; exit 1; }
    else
        diff -u jdk.err wc.err
    fi
    [[ "$expected" == "$actual" ]] || { echo "status $actual, expected $expected"; exit 1; }
    echo "PASS $agent -> $main ($version${launch:+ $launch})"
}
check SimpleAgent LauncherAgentProbe
check FullAgent LauncherAgentProbe
if ((version >= 9)); then
    check SimpleAgent NoMain
    check InheritedAgent LauncherAgentProbe 'java.lang.NoSuchMethodException: InheritedAgent.agentmain'
    check MissingAgent LauncherAgentProbe 'java.lang.ClassNotFoundException: MissingAgent'
    if (( version >= 21 )); then
        check PrivateAgent LauncherAgentProbe 'java.lang.IllegalAccessException: method PrivateAgent.agentmain must be declared public'
    fi
    check InstanceAgent LauncherAgentProbe 'java.lang.NullPointerException'
    check InitializerAgent LauncherAgentProbe 'java.lang.ExceptionInInitializerError'
    check FailedAgent LauncherAgentProbe 'java.lang.IllegalStateException: agent stopped'
fi

if [[ -n "$loader" ]]; then
    jar xf "$loader"
    prefix=org.springframework.boot.loader
    if [[ -f org/springframework/boot/loader/launch/JarLauncher.class ]]; then prefix+=.launch; fi
    cp classes/SimpleAgent.class .
    for layout in BOOT-INF WEB-INF; do
        mkdir -p "$layout/classes"
        cp app/LauncherAgentProbe.class "$layout/classes/"
        if [[ "$layout" == BOOT-INF ]]; then launch=JarLauncher; else launch=WarLauncher; fi
        check SimpleAgent LauncherAgentProbe '' "$launch"
        # Classes below the Boot loader boundary cannot be launcher agents.
        cp classes/FailedAgent.class "$layout/classes/"
        check FailedAgent LauncherAgentProbe 'java.lang.ClassNotFoundException: FailedAgent' "$launch"
    done
fi
