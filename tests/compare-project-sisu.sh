#!/usr/bin/env bash
# Exercise an unmodified processor JAR from a local Maven cache. Minimal
# fixture POMs isolate the two inputs used by the indexing processor.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
cache=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p empty src/main/java/app
artifact() {
    local group=$1 name=$2 version=$3
    local path=${group//.//}/$name/$version/$name-$version
    mkdir -p "repo/$(dirname "$path")"
    cp "$cache/$path.jar" "repo/$path.jar"
    echo "<project><groupId>$group</groupId><artifactId>$name</artifactId><version>$version</version>${4:-}</project>" >"repo/$path.pom"
    echo "repo/$path.jar"
}
inject=$(artifact javax.inject javax.inject 1)
sisu=$(artifact org.eclipse.sisu org.eclipse.sisu.inject 0.3.5 \
    '<dependencies><dependency><groupId>javax.inject</groupId><artifactId>javax.inject</artifactId><version>1</version></dependency></dependencies>')
processor=org.eclipse.sisu.space.SisuIndexAPT6
cat >src/main/java/app/Service.java <<'JAVA'
package app;
import javax.inject.Named;
@Named("outer")
public class Service {
    @Named("nested") public static class Nested {}
    public static class Unmarked {}
}
JAVA
index=META-INF/sisu/javax.inject.Named
if (( $# == 0 )); then set -- 8 11 17 21 25; fi
for release in "$@"; do
    javac --release "$release" -classpath "$inject" -processorpath "$sisu:$inject" \
        -processor "$processor" -d "reference/$release" src/main/java/app/Service.java
    grep -Fx 'app.Service$Nested' "reference/$release/$index"
    cat >unjw.config.json <<JSON
{"project":{"name":"service$release"},"compile": {"args": ["--release","$release"]},
 "dependencies":{"javax.inject:javax.inject":"1"},
 "processors":["$processor"],
  "buildDependencies":{"org.eclipse.sisu:org.eclipse.sisu.inject":{"version":"0.3.5"}},
 "build":{"repositories":["repo"]}}
JSON
    PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline
    unzip -p "build/service$release.jar" "$index" >actual
    diff -u "reference/$release/$index" actual
    echo "PASS SisuIndexAPT6 --release $release"
done
