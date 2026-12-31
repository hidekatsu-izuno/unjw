#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli="$PWD/target/debug/unjw"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p src/main/java src/main/resources
echo 'public class App { public static void main(String[] args) { System.out.println(123); } }' >src/main/java/App.java
echo 'class Removed {}' >src/main/java/Removed.java
echo foo >src/main/resources/note
echo '{"project":{"name":"app","mainClass":"App"},"compile": {"args": ["--release","17"]}}' >unjw.config.json
recompile() {
    "$cli" jar --offline >log
    grep -qx 'Running unjw JavaCompiler' log
    java -jar build/app.jar >actual
    grep -qx "$1" actual
}
reuse() {
    "$cli" jar --offline --locked >log
    grep '^Reusing compiled classes ' log
    if grep -qx 'Running unjw JavaCompiler' log; then exit 1; fi
}
recompile 123
cp build/app.jar first.jar
reuse
cmp first.jar build/app.jar
echo bar >src/main/resources/note
reuse
jar xf build/app.jar note
grep -qx bar note
sed -i s/123/456/ src/main/java/App.java
recompile 456
rm src/main/java/Removed.java
recompile 456
jar tf build/app.jar >entries
if grep -Eq 'Removed.class|stamp|unjw-compile' entries; then exit 1; fi
echo corrupted >build/.unjw-compile/classes/App.class
recompile 456
sed -i s/17/21/ unjw.config.json
recompile 456
reuse
echo 'PASS compiler reuse and invalidation on source, output and compiler option changes'
