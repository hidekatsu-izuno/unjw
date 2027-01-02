#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
java tests/fixtures/WriteRecordReaders.java "$work/classes"
echo 'class Sample { int data = 42; int get() { return 43; } }
class Helper { static { System.out.println("initialize helper"); } static int read(Sample value) { return 44; } }' >"$work/Sample.java"
javac --release 17 -d "$work/original" "$work/Sample.java"
javac --release 17 -cp "$work/classes:$work/original" -d "$work/classes" tests/fixtures/RecordReadersProbe.java
echo 'Class-Path: dependency.jar' >"$work/app.mf"
jar cfem "$work/app.jar" RecordReadersProbe "$work/app.mf" -C "$work/classes" .
for shape in removed changed private original; do
    case $shape in
        removed) source='class Sample {}' ;;
        changed) source='class Sample { static int data; static int get() { return 0; } }
            class Helper { static { System.out.println("initialize helper"); } int read(Sample s) { return 0; } }' ;;
        private) source='class Sample { private int data; private int get() { return 0; } }
            class Helper { static { System.out.println("initialize helper"); } private static int read(Sample s) { return 0; } }' ;;
    esac
    if [[ $shape != original ]]; then
        echo "$source" >"$work/Sample.java"
        javac --release 17 -d "$work/$shape" "$work/Sample.java"
    fi
    jar cf "$work/dependency.jar" -C "$work/$shape" .
    "$java" -jar "$work/app.jar" >"$work/ref"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/$shape.wasm" || { cat "$work/ref"; exit 1; }
    mv "$work/dependency.jar" "$work/$shape.jar"
    "$cli" run "$work/$shape.wasm" >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS RecordReadersProbe ($shape, Java $version)"
done
