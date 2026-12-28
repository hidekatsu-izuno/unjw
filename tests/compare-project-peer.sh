#!/usr/bin/env bash
# Provided APIs must be available to javac and tests, and absent at runtime.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/app/src/main/java"
cd "$work/app"
"$cli" init
grep -q '"peerDependencies"' unjw.config.json
cat >unjw.config.json <<'JSON'
{
  "project":{"name":"app","mainClass":"Main"},
  "compile":["--release","17"],
  "build":{"repositories":["repo"]}
}
JSON
cat >src/main/java/Main.java <<'JAVA'
public class Main {
    public static void main(String[] args) {
        System.out.println(demo.Api.value());
    }
}
JAVA
echo 'package demo; public class Api { public static String value(){return Support.value();} }' >Api.java
echo 'package demo; public class Support { public static String value(){return "provided";} }' >Support.java
javac --release 17 -d classes Api.java Support.java
mkdir -p repo/demo/support/1
echo '<project><groupId>demo</groupId><artifactId>support</artifactId><version>1</version></project>' >repo/demo/support/1/support-1.pom
jar cf repo/demo/support/1/support-1.jar -C classes demo/Support.class
for version in 1.0 1.1; do
    base=repo/demo/api/$version/api-$version
    mkdir -p "$(dirname "$base")"
    echo "<project><groupId>demo</groupId><artifactId>api</artifactId><version>$version</version><dependencies><dependency><groupId>demo</groupId><artifactId>support</artifactId><version>1</version></dependency></dependencies></project>" >"$base.pom"
    jar cf "$base.jar" -C classes demo/Api.class
done
echo '<metadata><versioning><release>1.1</release><versions><version>1.1</version></versions></versioning></metadata>' >repo/demo/api/maven-metadata.xml
"$cli" install --offline --peer demo:api:1.0
"$cli" install --locked --offline
"$cli" jar --offline --locked
python3 - <<'PY'
import json, pathlib, zipfile
app = json.load(open('unjw.lock'))['classpath']
test = json.load(open('unjw.lock'))['tests']['classpath']
assert len(app) == len(test) == 2
assert all(d['compile'] and not d['runtime'] for d in app)
assert [d['path'] for d in app] == [d['path'] for d in test if d['runtime']]
assert not list(pathlib.Path('build/lib').rglob('*.jar'))
with zipfile.ZipFile('build/app.jar') as jar:
    assert 'demo/Api.class' not in jar.namelist()
    assert b'Class-Path:' not in jar.read('META-INF/MANIFEST.MF')
PY
mkdir -p src/test/java
cat >src/test/java/PeerTest.java <<'JAVA'
public class PeerTest {
    public static void main(String[] args) {
        System.out.println(demo.Api.value());
        Main.main(args);
    }
}
JAVA
"$cli" test --offline --locked --launcher PeerTest >actual
printf 'provided\nprovided\n' >expected
diff -u expected actual
sha256sum unjw.config.json *.lock >before
if "$cli" install --offline demo:api:1.0 2>error; then exit 1; fi
grep -q 'both dependencies and peerDependencies' error
if "$cli" install --offline --dev --peer demo:api:1.0 2>error; then exit 1; fi
"$cli" outdated --offline --peer >report
grep -q $'demo:api\t1.0\t1.1' report
sha256sum -c before
"$cli" update --offline --peer
python3 - <<'PY'
import json
assert json.load(open('unjw.config.json'))['peerDependencies'] == {'demo:api':'1.1'}
project = json.load(open('unjw.lock'))
for lock in (project, project['tests']):
    assert lock['classpath'][0]['path'].endswith('api-1.1.jar')
PY
"$cli" uninstall --offline --peer demo:api
if grep -q 'demo:api' unjw.config.json unjw.lock; then exit 1; fi
