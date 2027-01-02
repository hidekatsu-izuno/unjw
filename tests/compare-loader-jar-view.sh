#!/usr/bin/env bash
# The application sees the JARs for the first time through guest file mounts.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/LoaderJarViewProbe.java
jar cfe "$work/app.jar" LoaderJarViewProbe -C "$work/classes" .
"$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
mkdir "$work/plugins"
for v in 8 11 17 21 25; do
    echo "package payload; public class Choice { static { System.out.println(\"class $v\"); } }" >"$work/Choice.java"
    javac --release 8 -Xlint:-options -d "$work/$v" "$work/Choice.java"
done
python3 - "$work" <<'PY'
from pathlib import Path
import sys, zipfile
work = Path(sys.argv[1])
for name in ('first', 'second'):
    with zipfile.ZipFile(work / 'plugins' / (name + '.jar'), 'w') as jar:
        jar.writestr('META-INF/MANIFEST.MF', 'Manifest-Version: 1.0\r\nMulti-Release: true\r\n\r\n')
        jar.writestr('fallback.txt', b'B')
        jar.writestr('META-INF/versions/8/fallback.txt', b'V')
        jar.writestr('META-INF/versions/7/too-old.txt', b'X')
        for v in (8, 11, 17, 21, 25):
            prefix = '' if v == 8 else f'META-INF/versions/{v}/'
            jar.writestr(prefix+'data.txt', bytes([v + (100 if name == 'second' else 0)]))
            if name == 'first':
                jar.write(work / str(v) / 'payload/Choice.class', prefix+'payload/Choice.class')
                jar.writestr(prefix+'folder/new name%20#runtime.txt', bytes([v]))
                jar.writestr(prefix+'META-INF/info', bytes([v]))
                if v > 8:
                    jar.writestr(prefix+'only.txt', bytes([v]))
PY
if (( $# == 0 )); then set -- default capped disabled forced changed changed-force changed-disabled; fi
for mode in "$@"; do
    change=()
    case "$mode" in
        changed) props=(-Djdk.util.jar.version=17); change=(false);;
        changed-force) props=(-Djdk.util.jar.enableMultiRelease=force); change=(true);;
        changed-disabled) props=(-Djdk.util.jar.enableMultiRelease=false); change=(force);;
        default) props=();;
        capped) props=(-Djdk.util.jar.version=16);;
        disabled) props=(-Djdk.util.jar.enableMultiRelease=false);;
        forced) props=(-Djdk.util.jar.enableMultiRelease=force);;
        *) echo "Unknown JAR view: $mode" >&2; exit 2;;
    esac
    "$java" "${props[@]}" -jar "$work/app.jar" "file:$work/plugins/first.jar" "file:$work/plugins/second.jar" "${change[@]}" >"$work/ref"
    "$cli" run --allow-dir "$work/plugins::/plugins" "${props[@]}" "$work/app.wasm" -- file:/plugins/first.jar file:/plugins/second.jar "${change[@]}" >"$work/out" || { cat "$work/ref" "$work/out"; exit 1; }
    diff -u "$work/ref" "$work/out"
    echo "PASS LoaderJarViewProbe (Java $release, $mode)"
done
