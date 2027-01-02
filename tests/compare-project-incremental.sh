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
grep -F 'Reusing compiled classes from 1/2 sources' log
test -z "$(find build -name '*.class' -print -quit)"
cp build/app.jar incremental.jar
rm build/.unjw-compile/stamp
# A clean rebuild must emit identical bytes.
rmdir build/.unjw-compile
recompile 456
cmp incremental.jar build/app.jar
rm src/main/java/Removed.java
recompile 456
jar tf build/app.jar >entries
if grep -Eq 'Removed.class|stamp|unjw-compile' entries; then exit 1; fi
echo corrupted >build/app.jar
recompile 456
sed -i s/17/21/ unjw.config.json
recompile 456
reuse
echo 'class Value { static final int N = 7; }' >src/main/java/Value.java
sed -i s/456/Value.N/ src/main/java/App.java
recompile 7
sed -i s/7/8/ src/main/java/Value.java
recompile 8
if grep -q Reusing log; then exit 1; fi
sed -i 's/Value.N/missing()/' src/main/java/App.java
cp build/app.jar valid.jar
if "$cli" jar --offline >log 2>&1; then exit 1; fi
cmp valid.jar build/app.jar
sed -i 's/missing()/Value.N/' src/main/java/App.java
reuse
# A method implementation change should keep its caller and discard all
# previously generated classes owned by the changed source.
echo 'class Value { static int get() { class Local {} return 9; } }' >src/main/java/Value.java
sed -i 's/Value.N/Value.get()/' src/main/java/App.java
recompile 9
jar tf build/app.jar | grep 'Local.class'
sed -i 's/class Local {} return 9;/return 101;/' src/main/java/Value.java
recompile 101
grep -F 'Reusing compiled classes from 1/2 sources' log
jar tf build/app.jar >entries
if grep 'Local.class' entries; then exit 1; fi
sed -i 's/"project":/"jar":{"args":["--no-compress"]},"project":/' unjw.config.json
"$cli" jar -- --offline --locked >log
grep -F 'Reusing compiled classes from 2/2 sources' log
python3 - <<'CHECK'
import zipfile
with zipfile.ZipFile('build/app.jar') as jar:
    assert all(item.compress_type == zipfile.ZIP_STORED for item in jar.infolist())
CHECK
echo 'PASS compiler reuse and invalidation on source, output and compiler option changes'
