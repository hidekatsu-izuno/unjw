#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/data"
for src in app bootstrap; do
    mkdir "$work/$src"
    for name in Early Bound Static AfterAppend Direct Data Instance Late ByName Constant OnlyApp; do
        if [[ $src == bootstrap && $name == OnlyApp ]]; then continue; fi
        cat >"$work/$src/$name.java" <<JAVA
package shadow;
public class $name {
    public int number;
    public $name(int n) { number = n + "$src".length(); }
    public int read() { return number * "$src".length(); }
    public static int value = "$src".length();
    public static int add(int n) { return n + value; }
    public static void update(long n, String text, int m) {
        value = (int) n + text.length() * m;
    }
    public static String origin() { return "$src"; }
}
JAVA
    done
    javac --release 11 -d "$work/$src" "$work/$src"/*.java
done
javac --release 11 -cp "$work/app" -d "$work/app" tests/fixtures/AgentShadowProbe.java
printf 'Main-Class: AgentShadowProbe\nLauncher-Agent-Class: AgentShadowProbe\n' >"$work/manifest"
jar cfm "$work/app.jar" "$work/manifest" -C "$work/app" shadow -C "$work/app" AgentShadowProbe.class
jar cf "$work/data/boot.jar" -C "$work/bootstrap" shadow
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
    "$java" -Xshare:off "-Dextra=$work/data/boot.jar" -jar "$work/app.jar" >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/removed"
    "$cli" run --allow-dir "$work/data::/data" -Dextra=/data/boot.jar "$work/app.wasm" >"$work/actual" || {
        diff -u "$work/expected" "$work/actual" || true
        exit 1
    }
    diff -u "$work/expected" "$work/actual"
    mv "$work/removed" "$work/app.jar"
    echo "PASS AgentShadowProbe (Java $version)"
done
