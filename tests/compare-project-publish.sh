#!/usr/bin/env bash
# Publish and consume a Maven release without a JDK or a network connection.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
reject() {
    if "$cli" "$@" >out 2>err; then
        echo "unexpected success: $*" >&2
        exit 1
    fi
}
test "$("$cli" --version)" = "unjw $version"
test "$("$cli" -V)" = "unjw $version"
mkdir -p lib/src/main/java/demo app/src/main/java/demo
cat >lib/unjw.config.json <<'JSON'
{"project":{"name":"common","groupId":"org.demo","version":"1.0"}}
JSON
echo 'package demo; public class Common { public static int get() { return 42; } }' >lib/src/main/java/demo/Common.java
reject publish --config lib/unjw.config.json --repository repo --version ../bad
reject publish --config lib/unjw.config.json --repository repo --group-id ..bad
reject publish --config lib/unjw.config.json --central --offline --dry-run --version 1-SNAPSHOT --bundle invalid.zip
reject publish --config lib/unjw.config.json --repository https://example.invalid --offline
"$cli" --config lib/unjw.config.json publish --offline --repository repo --dry-run >plan
grep -F 'repo/org/demo/common/1.0/common-1.0.jar' plan
test ! -e repo
"$cli" publish --config lib/unjw.config.json --offline --locked --repository repo --with-sources --with-javadoc
release=repo/org/demo/common/1.0/common-1.0
for suffix in .jar .pom -sources.jar -javadoc.jar; do test -s "$release$suffix"; done
reject publish --config lib/unjw.config.json --offline --repository repo
grep -F 'already exists' err
cat >app/unjw.config.json <<'JSON'
{"project":{"name":"app","mainClass":"demo.Main"},"build":{"outputDir":"dist","repositories":["../repo"]}}
JSON
echo 'package demo; public class Main { public static void main(String[] args) { System.out.println(Common.get()); } }' >app/src/main/java/demo/Main.java
cd app
reject install --offline org.demo:common:1.0
reject uninstall --offline org.demo:common
reject add --offline
"$cli" add --offline org.demo:common:1.0
"$cli" install --offline --locked
"$cli" compile --offline --locked
"$cli" build --offline --locked --target wasm --with-sources
test -s dist/classes/demo/Main.class
test -s dist/lib/0/common-1.0.jar
"$cli" publish --offline --locked --group-id org.demo --artifact-id client --version 2 --repository ../repo
python3 - <<'PY'
import xml.etree.ElementTree as ET, zipfile
base = '../repo/org/demo/client/2/client-2'
dep = ET.parse(base+'.pom').find('.//{*}dependency')
assert [dep.findtext('{*}'+x) for x in ['groupId','artifactId','version','scope']] == ['org.demo','common','1.0','compile']
with zipfile.ZipFile(base+'.jar') as z:
    assert 'demo/Main.class' in z.namelist()
    assert b'Class-Path:' not in z.read('META-INF/MANIFEST.MF')
PY
touch dist/user.jar dist/lib/0/other.jar
cp unjw.lock original
cd ..
"$cli" clean --config app/unjw.config.json --dry-run >plan
grep -F 'dist/app.wasm' plan
test -s app/dist/app.wasm
"$cli" --config app/unjw.config.json clean
"$cli" clean --config app/unjw.config.json
cd app
for path in classes lib/0/common-1.0.jar app.jar app-sources.jar app.wasm .unjw-compile; do
    test ! -e "dist/$path"
done
test -f dist/user.jar
test -f dist/lib/0/other.jar
cmp original unjw.lock
test -s ../repo/org/demo/client/2/client-2.jar
echo '["../unjw.lock"]' >dist/.unjw-outputs-app.json
reject clean
cmp original unjw.lock
echo 'PASS version, Maven publish, consumption and clean'
