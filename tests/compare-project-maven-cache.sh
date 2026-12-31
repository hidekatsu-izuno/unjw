#!/usr/bin/env bash
# Exercise Maven's default repository and unjw cache migration without a server.
set -euo pipefail
cd "$(dirname "$0")/.."
cli="$PWD/target/debug/unjw"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
export HOME="$work/home" XDG_CACHE_HOME="$work/cache"
unset MAVEN_REPO_LOCAL
repo="$HOME/.m2/repository"
central=https://repo.maven.apache.org/maven2
legacy="$XDG_CACHE_HOME/unjw/maven/$(printf %s "$central" | sha256sum | cut -d' ' -f1)"
base=org/demo/lib
artifact=$base/1/lib-1
mkdir -p "$repo/$base/1"
echo '<project><groupId>org.demo</groupId><artifactId>lib</artifactId><version>1</version></project>' >"$repo/$artifact.pom"
echo 'library' >"$repo/$artifact.jar"
echo '<metadata><versioning><release>1</release></versioning></metadata>' >"$repo/$base/maven-metadata-central.xml"
echo '{"project":{"name":"example"}}' >unjw.config.json
"$cli" install --offline org.demo:lib:latest
grep -Fq "$central" unjw.lock
if grep -Fq "$work" unjw.lock; then exit 1; fi
test ! -e "$legacy"
cp unjw.lock original

# The lock remains portable when the user changes Maven's local repository.
export REPO_NAME='shared repo'
cat >"$HOME/.m2/settings.xml" <<'XML'
<settings xmlns="http://maven.apache.org/SETTINGS/1.2.0">
  <!-- <localRepository>/ignored</localRepository> -->
  <localRepository>${user.home}/${env.REPO_NAME}</localRepository>
</settings>
XML
mv "$repo" "$HOME/$REPO_NAME"
"$cli" install --locked --offline
export MAVEN_REPO_LOCAL="$work/override"
mv "$HOME/$REPO_NAME" "$MAVEN_REPO_LOCAL"
"$cli" install --locked --offline
cmp original unjw.lock

# A different remote with identical coordinates must not see Central's files.
mkdir other
echo '{"build":{"repositories":["https://example.invalid/maven"]},"dependencies":{"org.demo:lib":"1"}}' >other/unjw.config.json
if "$cli" install --offline --config other/unjw.config.json 2>err; then exit 1; fi
grep -Fq 'missing Maven artifact' err

# Old caches work offline. A normal install verifies and imports missing files.
mkdir -p "$(dirname "$legacy")"
mv "$MAVEN_REPO_LOCAL" "$legacy"
mv "$legacy/$base/maven-metadata-central.xml" "$legacy/$base/maven-metadata.xml"
"$cli" install --offline --locked
test ! -e "$MAVEN_REPO_LOCAL"
cp "$legacy/$artifact.jar" saved.jar
echo changed >"$legacy/$artifact.jar"
if "$cli" install --locked 2>err; then exit 1; fi
grep -Fq 'checksum mismatch' err
test ! -e "$MAVEN_REPO_LOCAL/$artifact.jar"
cp saved.jar "$legacy/$artifact.jar"
"$cli" install --locked
cmp "$legacy/$artifact.jar" "$MAVEN_REPO_LOCAL/$artifact.jar"
cmp "$legacy/$artifact.pom" "$MAVEN_REPO_LOCAL/$artifact.pom"
cmp original unjw.lock

# An existing shared artifact takes precedence even when its checksum fails.
echo changed >"$MAVEN_REPO_LOCAL/$artifact.jar"
if "$cli" install --offline --locked 2>err; then exit 1; fi
grep -Fq 'checksum mismatch' err
grep -qx changed "$MAVEN_REPO_LOCAL/$artifact.jar"
cp saved.jar "$MAVEN_REPO_LOCAL/$artifact.jar"
"$cli" uninstall --offline org.demo:lib
cmp saved.jar "$MAVEN_REPO_LOCAL/$artifact.jar"
test -s "$MAVEN_REPO_LOCAL/$artifact.pom"
echo 'PASS Maven local repository, offline metadata, cache migration and uninstall'
