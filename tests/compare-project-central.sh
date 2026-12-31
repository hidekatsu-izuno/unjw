#!/usr/bin/env bash
# Explicit online smoke test. Use a fresh cache and a real Maven Central artifact.
set -euo pipefail
cd "$(dirname "$0")/.."
cli="$PWD/target/debug/unjw"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
export XDG_CACHE_HOME="$work/cache" MAVEN_REPO_LOCAL="$work/repository"
mkdir -p src/main/java
cat >unjw.config.json <<'JSON'
{
  "project":{"name":"central"},
  "dependencies":{"org.reactivestreams:reactive-streams":"1.0.4"}
}
JSON
echo 'public interface Example extends org.reactivestreams.Publisher<String> {}' >src/main/java/Example.java
"$cli" jar
grep -Fq 'https://repo.maven.apache.org/maven2' unjw.lock
test -s build/lib/0/reactive-streams-1.0.4.jar
artifact="$MAVEN_REPO_LOCAL/org/reactivestreams/reactive-streams/1.0.4/reactive-streams-1.0.4"
test -s "$artifact.pom"
cmp "$artifact.jar" build/lib/0/reactive-streams-1.0.4.jar
test ! -e "$XDG_CACHE_HOME/unjw/maven"
cp build/central.jar first.jar
"$cli" jar --locked --offline
cmp first.jar build/central.jar
echo 'Maven Central download and locked offline rebuild passed'
