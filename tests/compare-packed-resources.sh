#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work" tests/fixtures/PackedResourceProbe.java
javac --release 11 -d "$work" tests/fixtures/LargeResourceProbe.java
cd "$work"
python3 - <<'PY'
import random, zipfile
with zipfile.ZipFile('app.jar', 'w', compression=zipfile.ZIP_DEFLATED) as z:
    z.writestr('META-INF/MANIFEST.MF', 'Manifest-Version: 1.0\r\nMain-Class: packed.PackedResourceProbe\r\n\r\n')
    z.write('packed/PackedResourceProbe.class')
    z.write('packed/PackedResourceProbe$Counter.class')
    z.writestr('packed/hello.txt', b'Hello')
    z.writestr('packed/empty', b'')
    for i in range(512):
        z.writestr('packed/%d.txt' % i, 'prefix-%d-suffix' % i)
    z.writestr('data.bin', random.Random(827).randbytes(1024 * 1024))
with zipfile.ZipFile('large.jar', 'w', compression=zipfile.ZIP_DEFLATED) as z:
    z.writestr('META-INF/MANIFEST.MF', 'Manifest-Version: 1.0\r\nMain-Class: packed.LargeResourceProbe\r\n\r\n')
    z.write('packed/LargeResourceProbe.class')
    with z.open('data.bin', 'w') as data:
        for n in range(21):
            data.write(bytes([n, n + 16, n + 32, n + 64]) * 65536)
PY
args=(hello.txt /packed/511.txt 0.txt empty missing /data.bin)
"$java" -jar app.jar "${args[@]}" >expected
for version in "${@:-25}"; do
    "$cli" wasm --java-version "$version" app.jar -o app.wasm
    # The probe opens streams only. Pulling in the ZIP adapter also retains
    # a second copy of the incompressible DEFLATE entry.
    if LC_ALL=C grep -aFq 'resource-zip-open' app.wasm; then
        echo "Unexpected embedded JAR adapter in stream-only Wasm" >&2
        exit 1
    fi
    mv app.jar displaced.jar
    "$cli" run app.wasm -- "${args[@]}" >actual
    diff -u expected actual
    mv displaced.jar app.jar
    echo "PASS PackedResourceProbe (Java $version)"
    if (( version >= 11 )); then
        "$java" -jar large.jar >expected.large
        "$cli" wasm --java-version "$version" large.jar -o large.wasm
        mv large.jar displaced.jar
        "$cli" run large.wasm >actual.large
        diff -u expected.large actual.large
        mv displaced.jar large.jar
        echo "PASS LargeResourceProbe (Java $version)"
    fi
done
