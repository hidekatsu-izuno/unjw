#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/classes/pkg"
names=('pkg/!$&()*+,-.:@_~.txt' 'pkg/a b#c?d%e=f;g.txt' "pkg/a'b.txt"
       'pkg/[x]{y}^|<>"`.txt' 'pkg/日é.txt' 'pkg/😀.txt' 'pkg/literal%20.txt')
i=0
for name in "${names[@]}"; do
    printf '%s' "$i" >"$work/classes/$name"
    i=$((i+1))
done
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/JarEntryNameProbe.java
jar cfe "$work/app.jar" JarEntryNameProbe -C "$work/classes" .
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
"$java" -jar "$work/app.jar" "${names[@]}" >"$work/ref"
target/debug/unjw wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/removed.jar"
target/debug/unjw run "$work/app.wasm" -- "${names[@]}" >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS JAR entry names (Java $version)"
