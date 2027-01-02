#!/usr/bin/env bash
# A self-contained repository. Never fetch from Maven Central in this test.
set -euo pipefail
cd "$(dirname "$0")/.."
cli="$PWD/target/debug/unjw"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/demo" "$work/cache" "$work/conflict/src/test"
export XDG_CACHE_HOME="$work/cache"
cd "$work/conflict"
echo keep >src/test/java
if "$cli" init 2>error; then exit 1; fi
grep -q 'src/test/java' error
test ! -e unjw.config.json
grep -qx keep src/test/java
mkdir "$work/web" "$work/invalid"
cd "$work/invalid"
for package in 'com..app' 'com.class' '../outside' 'a/b' 'com.2foo'; do
    if "$cli" init --package-name "$package" 2>error; then exit 1; fi
done
if "$cli" init --type zip 2>error; then exit 1; fi
if "$cli" init --war 2>error; then exit 1; fi
test ! -e src && test ! -e .gitignore && test ! -e unjw.config.json
cd "$work/web"
printf '# keep\r\ntarget/\r\n**/build/\r\n.gradle\r\n!custom' >.gitignore
"$cli" init --type war --package-name com.example.web
test -d src/main/java/com/example/web
test -d src/test/java/com/example/web
test -d src/main/webapp/WEB-INF
test ! -e pom.xml
python3 - <<'PY'
import json, pathlib
assert json.load(open('unjw.config.json'))['project']['mainClass'] == 'com.example.web.Main'
raw = pathlib.Path('.gitignore').read_bytes()
assert raw.startswith(b'# keep\r\ntarget/\r\n**/build/\r\n.gradle\r\n!custom\r\n')
assert b'\n' not in raw.replace(b'\r\n', b'')
lines = raw.decode().splitlines()
assert not {'/target/', '/build/', '/.gradle/'} & set(lines)
assert {'/*.wasm', '*.class', '/pom.xml.tag'} <= set(lines)
PY
mkdir "$work/jar"
cp .gitignore "$work/jar/"
cd "$work/jar"
"$cli" init --type=jar --package-name=org.sample
test -d src/main/java/org/sample
test ! -e src/main/webapp
cmp .gitignore "$work/web/.gitignore"
cd "$work/demo"
"$cli" init
for dir in src/{main,test}/{java,resources}; do
    test -d "$dir"
done
test ! -e pom.xml
test ! -e src/main/webapp
grep -Fxq '/target/' .gitignore
grep -Fxq '/.gradle/' .gitignore
grep -Fxq '/build/' .gitignore
grep -Fxq '/*.wasm' .gitignore
mkdir src/main/java/example
cp unjw.config.json initial
if "$cli" init 2>error; then exit 1; fi
cmp initial unjw.config.json
"$cli" --config unjw.config.json jar --help >/dev/null
cat >unjw.config.json <<'JSON'
{
  "project": {"name":"demo","mainClass":"example.Main"},
  "dependencies": {"demo:api":"1","demo:extra":{"version":"1","scope":"runtime"}},
  "compile": {"args": ["--release","17"]},
  "build": {"repositories":["repo"]}
}
JSON
mkdir -p source/demo classes
echo 'package demo; public class Shared { public static String value(){return "resolved";} }' >source/demo/Shared.java
javac --release 17 -d classes source/demo/Shared.java
for name in api extra shared bom; do
    base=repo/demo/$name/1
    mkdir -p "$base"
    pom="$base/$name-1.pom"
    echo "<project><modelVersion>4.0.0</modelVersion><groupId>demo</groupId><artifactId>$name</artifactId><version>1</version>" >"$pom"
    case $name in
        api)
            cat >>"$pom" <<'XML'
<dependencyManagement><dependencies>
<dependency><groupId>demo</groupId><artifactId>bom</artifactId><version>1</version><type>pom</type><scope>import</scope></dependency>
</dependencies></dependencyManagement>
<dependencies>
<dependency><groupId>demo</groupId><artifactId>shared</artifactId></dependency>
<dependency><groupId>demo</groupId><artifactId>unavailable</artifactId><version>1</version><optional>true</optional></dependency>
</dependencies>
XML
            ;;
        bom)
            cat >>"$pom" <<'XML'
<properties><shared.version>1</shared.version></properties>
<dependencyManagement><dependencies>
<dependency><groupId>demo</groupId><artifactId>shared</artifactId><version>${shared.version}</version></dependency>
</dependencies></dependencyManagement>
XML
            ;;
    esac
    echo '</project>' >>"$pom"
    if [[ $name == shared ]]; then
        jar cf "$base/$name-1.jar" -C classes .
    elif [[ $name != bom ]]; then
        jar cf "$base/$name-1.jar" "$pom"
    fi
done
cat >src/main/java/example/Main.java <<'JAVA'
package example;
public class Main {
    public static void main(String[] args) {
        System.out.println("main-ran-" + demo.Shared.value());
    }
}
JAVA
echo app-resource >src/main/resources/probe.txt
if "$cli" compile --release 17 -d direct source/demo/Shared.java 2>err; then exit 1; fi
grep -F 'unjw jar' err
if "$cli" build --target compile --offline 2>err; then exit 1; fi
test ! -e build/classes
test ! -e build/demo.jar
"$cli" jar --offline
test -s build/demo.jar
test ! -e build/demo.wasm
"$cli" build --target=wasm --offline
test -s build/demo.wasm
cp build/demo.wasm previous.wasm
cp build/demo.jar previous.jar
"$cli" build --offline >default-build
if grep -q '^AOT ' default-build; then exit 1; fi
if [[ $(uname -s) == Linux ]]; then
    sed -i 's/"build": {/"build": {"wasm":{"args":["--with-aot-cache"]},/' unjw.config.json
fi
"$cli" build --offline >first
cmp previous.jar build/demo.jar
cmp previous.wasm build/demo.wasm
! grep -q main-ran first
test -s build/demo.jar && test -s build/demo.wasm
test -s unjw.lock
jar tf build/demo.jar | grep '^probe.txt$'
java -jar build/demo.jar >expected
grep -qx main-ran-resolved expected
"$cli" run --allow-dir "" build/demo.wasm >actual
diff -u expected actual
"$cli" --config unjw.config.json build --offline --locked >second
if [[ $(uname -s) == Linux ]]; then
    grep 'AOT created' first
    grep 'AOT reused' second
    "$cli" build --offline --aot-cache-dir "$PWD/build-cache" >build-custom
    grep -F "AOT cache $PWD/build-cache/" build-custom
    "$cli" wasm --offline >direct-wasm
    if grep -q '^AOT ' direct-wasm; then exit 1; fi
    "$cli" wasm --with-aot-cache --offline --locked | grep 'AOT reused'
fi
sed -i '/"compile":/a\  "wasm": {"args": ["--split-jar","shared-1.jar"]},' unjw.config.json
"$cli" build --target wasm --offline --locked
test -s build/demo.libs/shared-1.wasm
"$cli" run --allow-dir "" build/demo.wasm >actual
diff -u expected actual
if [[ $(uname -s) == Linux ]]; then
    "$cli" wasm -- --with-aot-cache --aot-cache-dir "$PWD/project-cache" --offline --locked >custom
    grep -F "AOT cache $PWD/project-cache/" custom
    # A changed main module needs a fresh artifact, followed by reuse.
    "$cli" wasm -- --with-aot-cache --offline --locked >split
    sed -i 's/main-ran-/changed-/' src/main/java/example/Main.java
    "$cli" build --offline --locked >changed
    grep -E '^AOT created .*demo\.wasm$' changed
    "$cli" wasm -- --with-aot-cache --offline --locked >repeat
    grep -E '^AOT reused .*demo\.wasm$' repeat
    grep -E '^AOT reused .*shared-1' repeat
    "$cli" run --allow-dir "" build/demo.wasm >actual
    grep -qx changed-resolved actual
fi
echo corrupt >>repo/demo/shared/1/shared-1.jar
if "$cli" build --offline --locked >out 2>error; then exit 1; fi
grep 'checksum mismatch' error
echo 'PASS project init, Maven BOM, offline build, JAR, Wasm and cache'
