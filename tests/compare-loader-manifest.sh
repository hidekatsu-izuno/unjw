#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root=$work/deployment
mkdir -p "$root/lib" "$root/config"
printf 'package payload; public class Message { static { System.out.println("transitive"); } }\n' >"$work/Message.java"
javac --release 8 -Xlint:-options -d "$work/T" "$work/Message.java"
javac --release 8 -Xlint:-options -d "$work/R" tests/fixtures/LoaderManifestProbe.java
for name in R A T B X Y Z; do
    mkdir -p "$work/$name"
    printf '%s' "$name" >"$work/$name/shared.txt"
done
printf D >"$root/config/shared.txt"
printf Q >"$root/config/dir-only.txt"
touch "$work/A/first.txt" "$work/B/last.txt"
# A malformed URL discards the entire referring JAR and both sides of
# its dependency list. A later valid sibling must still be reachable.
printf 'Class-Path: left.jar unknown-handler:item right.jar\n' >"$work/bad.mf"
jar cfm "$root/lib/bad.jar" "$work/bad.mf" -C "$work/X" .
jar cf "$root/lib/left.jar" -C "$work/Y" .
jar cf "$root/lib/right.jar" -C "$work/Z" .
# The encoded spelling points at the same bytes but has a distinct loader URL.
printf 'Class-Path: lib/a.jar lib/bad.jar URL:lib/b.jar lib/a.jar lib/%%61.jar\n' >"$work/root.mf"
printf 'Class-Path: absent.jar transitive%%20dep.jar ../config/\n' >"$work/a.mf"
printf 'Class-Path: jar:file:/missing.jar!/ a.jar\n' >"$work/t.mf"
jar cfm "$root/lib/transitive dep.jar" "$work/t.mf" -C "$work/T" .
jar cfm "$root/lib/a.jar" "$work/a.mf" -C "$work/A" .
jar cf "$root/lib/b.jar" -C "$work/B" .
jar cfem "$root/app.jar" LoaderManifestProbe "$work/root.mf" -C "$work/R" .
"$java" -jar "$root/app.jar" >"$work/ref"
"$cli" wasm --java-version "$release" "$root/app.jar" -o "$work/app.wasm"
mv "$root" "$work/saved"
"$cli" run "$work/app.wasm" >"$work/out" || { cat "$work/out"; exit 1; }
diff -u "$work/ref" "$work/out"
# The launch JAR itself cannot provide main if its loader is unusable.
echo 'public class Unusable { public static void main(String[] args) {} }' >"$work/Unusable.java"
javac --release 8 -Xlint:-options -d "$work/R" "$work/Unusable.java"
jar cfem "$work/unusable.jar" Unusable "$work/bad.mf" -C "$work/R" Unusable.class
if "$java" -jar "$work/unusable.jar" >"$work/java-error" 2>&1; then
    echo 'Unexpected launch with malformed root Class-Path' >&2
    exit 1
fi
grep -q 'Unusable' "$work/java-error"
if "$cli" wasm --java-version "$release" "$work/unusable.jar" -o "$work/bad.wasm" >"$work/error" 2>&1; then
    echo 'Unexpected compilation with malformed root Class-Path' >&2
    exit 1
fi
grep -q 'invalid manifest Class-Path' "$work/error"
echo "PASS LoaderManifestProbe (Java $release)"
