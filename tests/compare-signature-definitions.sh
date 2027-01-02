#!/usr/bin/env bash
# Compile against a valid hierarchy, then deploy a binary-incompatible replacement.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
version=${version#1.}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/original" tests/fixtures/SignatureDefinitionProbe.java
if [[ -n ${1:-} ]]; then
    loader=$(realpath "$1")
    (cd "$work" && jar xf "$loader")
fi

compare() {
    local app=$1 mode=$2 expected=0 actual=0
    "$java" -jar "$app" >"$work/jdk.out" 2>"$work/jdk.err" || expected=$?
    if [[ $mode == reflection ]]; then
        [[ $expected == 0 && $(wc -l <"$work/jdk.out") == 6 ]]
    else
        [[ $expected == 1 && ! -s $work/jdk.out && -s $work/jdk.err ]]
    fi
    "$cli" wasm --java-version "$version" "$app" -o "$work/app.wasm"
    mv "$app" "$work/saved.jar"
    "$cli" run "$work/app.wasm" >"$work/wc.out" 2>"$work/wc.err" || actual=$?
    diff -u "$work/jdk.out" "$work/wc.out"
    diff -u "$work/jdk.err" "$work/wc.err"
    [[ $expected == "$actual" ]]
    echo "PASS $case_name $mode (Java $version)"
}

for case_name in incompatible cycle wrong-name; do
    classes="$work/$case_name"
    cp -r "$work/original" "$classes"
    case $case_name in
        incompatible)
            echo 'package launch; interface Base {}' >"$work/Base.java"
            javac --release 8 -Xlint:-options -d "$classes" "$work/Base.java"
            ;;
        cycle)
            echo 'package launch; class Base extends Arg {} class Arg {}' >"$work/Base.java"
            javac --release 8 -Xlint:-options -d "$classes" "$work/Base.java"
            cp "$work/original/launch/Arg.class" "$classes/launch/"
            ;;
        wrong-name)
            cp "$classes/launch/Base.class" "$classes/launch/Arg.class"
            ;;
    esac
    jar cfe "$work/app.jar" launch.BrokenEntry -C "$classes" .
    compare "$work/app.jar" launch
    jar cfe "$work/app.jar" launch.SignatureDefinitionProbe -C "$classes" .
    compare "$work/app.jar" reflection
    if [[ -n ${loader:-} ]]; then
        for layout in BOOT-INF WEB-INF; do
            launcher=JarLauncher ext=jar
            if [[ $layout == WEB-INF ]]; then launcher=WarLauncher ext=war; fi
            mkdir -p "$work/$layout/classes"
            cp -r "$classes/launch" "$work/$layout/classes/"
            printf 'Main-Class: org.springframework.boot.loader.launch.%s\nStart-Class: launch.BrokenEntry\n' "$launcher" >"$work/manifest"
            jar c0fm "$work/app.$ext" "$work/manifest" -C "$work" org -C "$work" META-INF -C "$work" "$layout"
            compare "$work/app.$ext" "$launcher"
        done
    fi
done
