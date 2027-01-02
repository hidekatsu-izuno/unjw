#!/usr/bin/env bash
# Command defaults, explicit overrides and strict object syntax.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
reject() {
    if "$cli" "$@" >out 2>err; then echo "unexpected success: $*" >&2; exit 1; fi
}
echo '{"init":{"args":["--type=war","--package-name","org.example"]}}' >template.json
"$cli" init -- --config template.json --type jar
test -d src/main/java/org/example
test ! -e src/main/webapp
python3 - "$cli" <<'PY'
import json, subprocess, sys
config=json.load(open('unjw.config.json'))
assert config['build']['targets'] == ['wasm']
assert config['build']['wasm'] == {'args': []}
assert 'aot' not in config
for invalid in [{'aot':{'args':[]}}, {'build':{'targets':['aot']}}, {'build':{'wasm':[]}}, {'build':{'wasm':{'args':'bad'}}}]:
    with open('invalid.json','w') as out:
        json.dump(invalid,out)
    assert subprocess.run([sys.argv[1],'--config','invalid.json','tree','--offline'],capture_output=True).returncode
for key in 'init install add remove tree update outdated clean publish compile jar wasm native run test build'.split():
    assert isinstance(config[key]['args'],list),key
    for value in [[],['--offline'],[[]],{'args':'bad'},{'args':[], 'bogus':True}]:
        with open('invalid.json','w') as out:
            json.dump({key:value},out)
        r=subprocess.run([sys.argv[1],'--config','invalid.json','tree','--offline'],capture_output=True)
        assert r.returncode and b'invalid.json' in r.stderr,(key,value,r.stderr)
PY
cat >unjw.config.json <<'JSON'
{
  "project":{"name":"sample","groupId":"org.demo","version":"1"},
  "build":{"outputDir":"dist","repositories":["repo"],"args":["--target=jar","--offline","--locked"]},
  "compile":{"args":["--release","17","--locked"]},
  "jar":{"args":["--with-sources","--offline"]},
  "install":{"args":["--offline","--locked"]},
  "tree":{"args":["--offline","--locked"]},
  "add":{"args":["--offline","--dev"]},
  "remove":{"args":["--offline","--dev"]},
  "outdated":{"args":["--offline","--latest"]},
  "update":{"args":["--offline","--latest"]},
  "publish":{"args":["--repository","saved","--version","2","--offline","--with-javadoc"]},
  "clean":{"args":["--dry-run"]}
}
JSON
echo 'package org.example; public class Library {}' >src/main/java/org/example/Library.java
reject install
reject tree
reject compile
"$cli" tree --offline
reject build --target compile
reject build --target aot
reject build --target aot-cache
reject build aot
for version in 1 2; do
    base=repo/org/demo/api/$version
    mkdir -p "$base"
    echo "<project><groupId>org.demo</groupId><artifactId>api</artifactId><version>$version</version></project>" >"$base/api-$version.pom"
    echo dummy >"$base/api-$version.jar"
done
echo '<metadata><versioning><release>2</release></versioning></metadata>' >repo/org/demo/api/maven-metadata.xml
"$cli" add -- org.demo:api:1
python3 -c 'import json; assert json.load(open("unjw.config.json"))["devDependencies"]["org.demo:api"]=="1"'
"$cli" outdated >report
grep -F $'org.demo:api\t1\t2' report
"$cli" update
"$cli" remove -- org.demo:api
"$cli" add -- --peer org.demo:api:1
"$cli" remove -- --peer org.demo:api
"$cli" install
"$cli" tree
"$cli" build -- --target jar
test ! -e dist/classes
jar tf dist/sample.jar | grep -Fx org/example/Library.class
"$cli" build
test -s dist/sample-sources.jar
test ! -e dist/sample.wasm
reject publish --dry-run
"$cli" publish -- --dry-run >plan
grep -F 'saved/org/demo/sample/2/sample-2-javadoc.jar' plan
test ! -e saved
"$cli" --config unjw.config.json publish -- --repository chosen --version 3
test -s chosen/org/demo/sample/3/sample-3-javadoc.jar
test ! -e saved
"$cli" clean >plan
grep -F 'Would remove' plan
test -s dist/sample.jar
"$cli" clean --config unjw.config.json
test ! -e dist/sample.jar
"$cli" jar --offline
test ! -e dist/sample-sources.jar
"$cli" jar -- --offline
test -s dist/sample-sources.jar
for option in --release --drop --status --central-url --config; do
    echo "{\"publish\":{\"args\":[\"$option\",\"bad\"]}}" >invalid.json
    reject publish -- --config invalid.json --dry-run
    grep -F 'unsupported default option' err
done
echo '{"build":[]}' >unjw.config.json
reject build
grep -F 'args' err
"$cli" build --help >/dev/null
"$cli" --version
echo 'PASS subcommand object defaults, migration errors, overrides and deployment controls'
