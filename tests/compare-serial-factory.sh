#!/usr/bin/env bash
# Use a single linked JAR for every startup setting, including classes
# that have no direct constructor references in application bytecode.
set -euo pipefail
cd "$(dirname "$0")/.."
java=${UNJW_REFERENCE_JAVA:-java}
cli=${UNJW_CLI:-target/debug/unjw}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -d "$work/classes" tests/fixtures/StartupFactoryProbe.java
jar cfe "$work/app.jar" StartupFactoryProbe -C "$work/classes" .
"$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
for name in 'StartupFactoryProbe$Factory' security missing.Factory 'StartupFactoryProbe$Failed' 'StartupFactoryProbe$Inaccessible' java.lang.String; do
    options=('-Djdk.serialFilter=maxarray=1')
    if [[ $name != security ]]; then options+=("-Djdk.serialFilterFactory=$name"); fi
    "$java" "${options[@]}" -jar "$work/app.jar" >"$work/expected" 2>"$work/log" || { cat "$work/log" >&2; exit 1; }
    "$cli" run --allow-dir "" "${options[@]}" "$work/app.wasm" -- >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS StartupFactoryProbe ($name, Java $release)"
done

printf '%s\n' 'jdk.serialFilterFactory=StartupFactoryProbe$Factory' 'jdk.serialFilter=maxarray=1' >"$work/settings"
"$java" "-Djava.security.properties=$work/settings" -jar "$work/app.jar" file >"$work/expected"
"$cli" run --allow-dir "$work::/data" -Djava.security.properties=/data/settings "$work/app.wasm" -- file >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS StartupFactoryProbe (security file, Java $release)"
