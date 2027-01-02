#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/data"
printf 'Z' >"$work/late.txt"
printf 'Y' >"$work/名前 %#.txt"
javac --release 11 -d "$work/extra" tests/fixtures/agentappend/LateType.java
jar cf "$work/data/extra.jar" -C "$work/extra" . -C "$work" late.txt -C "$work" '名前 %#.txt'
javac --release 11 -d "$work/classes" tests/fixtures/SystemLoaderAppendProbe.java
printf 'Main-Class: SystemLoaderAppendProbe\nLauncher-Agent-Class: SystemLoaderAppendProbe$Agent\n' >"$work/manifest"
jar cfm "$work/app.jar" "$work/manifest" -C "$work/classes" .
loader='-Djava.system.class.loader=SystemLoaderAppendProbe$Loader'
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
    "$java" -Xshare:off "$loader" "-Dprobe.path=$work/data/extra.jar" -jar "$work/app.jar" >"$work/expected"
    "$cli" wasm --java-version "$version" "$loader" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/removed.jar"
    "$cli" run --allow-dir "$work/data::/data" -Dprobe.path=/data/extra.jar "$work/app.wasm" >"$work/actual" || { diff -u "$work/expected" "$work/actual" || true; exit 1; }
    diff -u "$work/expected" "$work/actual"
    mv "$work/removed.jar" "$work/app.jar"
    echo "PASS SystemLoaderAppendProbe (Java $version)"
done
