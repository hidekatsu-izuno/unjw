#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root=$work/deployment
mkdir -p "$root/dir" "$root/alternate/sub" "$work/classes"
ln -s alternate/sub "$root/link"
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ManifestClassPathProbe.java
python3 - "$root" <<'PY'
from pathlib import Path
from zipfile import ZipFile
import sys
root = Path(sys.argv[1])
for name, marker in [
    ('single.jar', 'S'), ('missing.jar', 'M'), ('other.jar', 'O'),
    ('redirect.jar', 'W'), ('alternate/redirect.jar', 'L'),
    ('?test.jar', 'Q'), ('app.jar?test.jar', 'A'),
]:
    with ZipFile(root / name, 'w') as jar:
        jar.writestr('manifest-path.txt', marker)
PY
# Absolute paths keep their dot segments, while relative Class-Path
# entries resolve them before opening the file.
paths="single.jar $root/./single.jar file:$root/dir/../single.jar"
paths+=" $root/absent/../missing.jar absent/../other.jar ?test.jar"
paths+=" file://localhost$root/link/../redirect.jar"
printf 'Class-Path: %s\n' "$paths" > "$work/app.mf"
jar cfem "$root/app.jar" ManifestClassPathProbe "$work/app.mf" -C "$work/classes" .
"$java" -jar "$root/app.jar" >"$work/ref"
"$cli" wasm --java-version "$version" "$root/app.jar" -o "$work/app.wasm"
mv "$root" "$work/relocated"
"$cli" run "$work/app.wasm" >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS manifest URL paths (Java $version)"
