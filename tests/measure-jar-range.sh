#!/usr/bin/env bash
# Compare sparse JarURLConnection reads and report peak RSS on Linux.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work" tests/fixtures/JarRangeProbe.java
cd "$work"
python3 - <<'PY'
import zipfile
with zipfile.ZipFile('app.jar', 'w') as jar:
    jar.writestr('META-INF/MANIFEST.MF', 'Manifest-Version: 1.0\r\nMain-Class: JarRangeProbe\r\n\r\n')
    jar.write('JarRangeProbe.class')
    with jar.open('data.bin', 'w') as data:
        for n in range(48):
            data.write(bytes([n+1, n+2]) * (512 * 1024))
    jar.writestr('tail.txt', 'Z', compress_type=zipfile.ZIP_DEFLATED)
PY
"$java" -jar app.jar >expected
/usr/bin/time -f 'compile %M KiB' "$cli" wasm --java-version "$version" app.jar -o app.wasm
mv app.jar displaced.jar
/usr/bin/time -f 'run %M KiB' "$cli" run --aot-cache-dir "$work/cache" app.wasm >actual
diff -u expected actual
/usr/bin/time -f 'repeat %M KiB' "$cli" run --aot-cache-dir "$work/cache" app.wasm >actual
diff -u expected actual
echo "PASS JarRangeProbe (Java $version)"
