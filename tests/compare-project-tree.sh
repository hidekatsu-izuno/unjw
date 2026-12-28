#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir app
echo '{}' >app/unjw.config.json
"$cli" tree --config app/unjw.config.json --offline | grep -F '(no dependencies)'
cat >app/unjw.config.json <<'JSON'
{
  "project":{"name":"sample"},
  "build":{"repositories":["repo"]},
  "dependencies":{
    "demo:api":"latest",
    "demo:blocked":"exclude",
    "demo:impl":{"version":"1","scope":"runtime","classifier":"jdk17"},
    "demo:common":"2"
  },
  "peerDependencies":{"demo:host":"1"},
  "processors":["demo.Tool"],
  "devDependencies":{"demo:checks":"1"},
  "buildDependencies":{
    "demo:tool":{"version":"1"}
  }
}
JSON
pom() {
    local base=app/repo/demo/$1/$2/$1-$2
    mkdir -p "$(dirname "$base")"
    echo "<project><groupId>demo</groupId><artifactId>$1</artifactId><version>$2</version><dependencies>" >"$base.pom"
    shift 2
    for child in "$@"; do
        echo "<dependency><groupId>demo</groupId><artifactId>$child</artifactId><version>1</version></dependency>" >>"$base.pom"
    done
    echo '</dependencies></project>' >>"$base.pom"
}
pom api 1 bridge blocked common other
pom bridge 1 leaf
pom leaf 1
pom other 1 leaf
pom impl 1 common
pom common 2
pom host 1
pom checks 1
pom tool 1
echo '<metadata><versioning><release>1</release></versioning></metadata>' >app/repo/demo/api/maven-metadata.xml
cat >expected <<'TREE'
sample
Application
├── demo:api:1 (compile)
│   ├── demo:bridge:1 (compile)
│   │   └── demo:leaf:1 (compile)
│   └── demo:other:1 (compile)
├── demo:impl:1 [classifier=jdk17] (runtime)
├── demo:common:2 (compile)
└── demo:host:1 (provided)

Tests
├── demo:api:1 (compile)
│   ├── demo:bridge:1 (compile)
│   │   └── demo:leaf:1 (compile)
│   └── demo:other:1 (compile)
├── demo:impl:1 [classifier=jdk17] (runtime)
├── demo:common:2 (compile)
├── demo:host:1 (compile)
└── demo:checks:1 (compile)

Annotation processors
└── demo:tool:1 (runtime)
TREE
sha256sum app/unjw.config.json >orig
"$cli" --config app/unjw.config.json tree --offline >actual
diff -u expected actual
sha256sum -c orig
if compgen -G 'app/*.lock' >/dev/null; then exit 1; fi
cd app
if "$cli" tree --locked --offline 2>error; then exit 1; fi
if "$cli" tree demo:api 2>error; then exit 1; fi
for pom in repo/demo/*/*/*.pom; do echo "$pom" >"${pom%.pom}.jar"; done
mv repo/demo/impl/1/impl-1.jar repo/demo/impl/1/impl-1-jdk17.jar
"$cli" install --offline
sha256sum unjw.config.json *.lock >checksums
echo '<metadata><versioning><release>2</release></versioning></metadata>' >repo/demo/api/maven-metadata.xml
"$cli" tree --offline --locked >actual
diff -u ../expected actual
sha256sum -c checksums
echo 'PASS dependency tree, scopes, exclusions, conflict mediation and locks'
