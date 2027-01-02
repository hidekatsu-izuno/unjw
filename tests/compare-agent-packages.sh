#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/data"
# The first appended JAR duplicates locked.Base, attempts to extend locked
# and seal open, and introduces two new packages with different seal rules.
make_classes() {
    local root=$1 item pkg type
    shift
    for item in "$@"; do
        pkg=${item%.*}
        type=${item#*.}
        mkdir -p "$work/src/$root/$pkg"
        printf 'package %s; public class %s { public static String origin() { return "%s"; } }\n' \
            "$pkg" "$type" "$root" >"$work/src/$root/$pkg/$type.java"
    done
    javac --release 11 -d "$work/$root" "$work/src/$root"/*/*.java
}
make_classes app locked.Base open.Base fresh.Archive common.Archive reverse.Archive
make_classes first locked.Base locked.Extra open.Extra fresh.One fresh.Two common.One reverse.One
make_classes second fresh.Conflict common.Two
javac --release 11 -cp "$work/app" -d "$work/app" tests/fixtures/AgentPackageProbe.java
cat >"$work/manifest" <<'MF'
Main-Class: AgentPackageProbe
Launcher-Agent-Class: AgentPackageProbe
Implementation-Title: app

Name: reverse/
Sealed: true

Name: locked/
Sealed: true

MF
jar cfm "$work/app.jar" "$work/manifest" -C "$work/app" .
cat >"$work/manifest" <<'MF'
Implementation-Title: first

Name: fresh/
Implementation-Title: fresh section
Sealed: true

Name: open/
Sealed: true

MF
jar cfm "$work/data/first.jar" "$work/manifest" -C "$work/first" .
printf 'Implementation-Title: second\n' >"$work/manifest"
jar cfm "$work/data/second.jar" "$work/manifest" -C "$work/second" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
    "$java" -Xshare:off "-Dbase=$work/data" -jar "$work/app.jar" >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/removed"
    "$cli" run --allow-dir "$work/data::/data" -Dbase=/data "$work/app.wasm" >"$work/actual" || {
        diff -u "$work/expected" "$work/actual" || true
        exit 1
    }
    diff -u "$work/expected" "$work/actual"
    mv "$work/removed" "$work/app.jar"
    echo "PASS AgentPackageProbe (Java $version)"
done
