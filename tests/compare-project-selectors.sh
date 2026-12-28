#!/usr/bin/env bash
# Verify "latest" pins and global "exclude" rules against a local repository.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
artifact() {
    local base=repo/demo/$1/$2/$1-$2
    mkdir -p "$(dirname "$base")"
    echo "<project><groupId>demo</groupId><artifactId>$1</artifactId><version>$2</version>
    <dependencies><dependency><groupId>demo</groupId><artifactId>blocked</artifactId><version>1</version></dependency></dependencies></project>" >"$base.pom"
    echo "$base" >"$base.jar"
}
release() {
    echo "<metadata><versioning><release>$2</release><versions><version>$2</version><version>99-SNAPSHOT</version></versions></versioning></metadata>" >"repo/demo/$1/maven-metadata.xml"
}
for module in peer tool test api; do
    artifact "$module" 1
    release "$module" 1
done
# The blocked artifact is deliberately missing, including its POM.
echo '{"build":{"repositories":["repo"]}}' >unjw.config.json
"$cli" install --offline demo:blocked:exclude
"$cli" install --offline demo:api:latest
"$cli" install --offline --peer demo:peer:latest
python3 - <<'PY'
import json
p='unjw.config.json'
d=json.load(open(p))
d['processors']=['demo.Tool']
d['buildDependencies']={'demo:tool':'latest'}
d['devDependencies']={'demo:test':{},'demo:blocked':'latest'}
d['dependencyManagement']={'demo:test':'latest'}
json.dump(d,open(p,'w'))
PY
"$cli" install --offline
cp unjw.config.json original
sha256sum *.lock >pins
for module in peer tool test api; do release "$module" 2; done
"$cli" install --offline --locked
"$cli" install --offline
"$cli" outdated --offline >report
for module in peer tool test api; do grep -q "^demo:$module" report; done
if grep -q blocked report *.lock; then exit 1; fi
if "$cli" update --offline >out 2>err; then exit 1; fi
sha256sum -c pins
cmp original unjw.config.json
for module in peer tool test api; do artifact "$module" 2; done
"$cli" update --offline --peer
grep -q 'peer-2.jar' unjw.lock
grep -q 'api-1.jar' unjw.lock
"$cli" update --offline
for module in peer tool test api; do
    release "$module" 3
    artifact "$module" 3
done
"$cli" update --offline --latest
cmp original unjw.config.json
python3 - <<'PY'
import json
project=json.load(open('unjw.lock'))
for lock, modules in [(project,['api','peer']),(project['tests'],['api','peer','test']),(project['processors'],['tool'])]:
    assert lock['versions']=={'demo:'+m+':latest':'3' for m in modules}, lock
    assert {x['path'].split('/')[-1] for x in lock['classpath']}=={m+'-3.jar' for m in modules}
    assert 'blocked' not in str(lock)
PY
"$cli" outdated --offline | grep 'No updates found'
mv repo/demo/api/maven-metadata.xml metadata
"$cli" install --offline --locked
if "$cli" uninstall --offline demo:blocked >out 2>err; then exit 1; fi
grep -q 'demo:blocked' err
cmp original unjw.config.json
echo 'PASS latest pins, updates and global exclusions'
