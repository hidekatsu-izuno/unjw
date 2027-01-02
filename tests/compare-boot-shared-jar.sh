#!/usr/bin/env bash
# Exercise identical dependency snapshots under distinct classpath URLs.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/root/BOOT-INF/classes" "$work/plugins" "$work/classes"
(cd "$work/root" && jar xf "$loader")
echo 'public class SharedCode { public static int result() { return 42; } }' >"$work/SharedCode.java"
for n in {1..256}; do echo "class Extra$n {}"; done >>"$work/SharedCode.java"
javac --release 17 -d "$work/classes" "$work/SharedCode.java"
javac --release 17 -cp "$work/classes" -d "$work/root/BOOT-INF/classes" tests/fixtures/boot/SharedJarProbe.java
cd "$work"
printf 'ABCD' >classes/shared.bin
# A single raw resource block with a distinct length and checksum.
truncate -s 131071 classes/shared.bin
printf 'Multi-Release: true\n' >multi.mf
printf '0' >classes/release.bin
for release in 17 21 25; do
    mkdir -p "classes/META-INF/versions/$release"
    printf "%s" "$release" >"classes/META-INF/versions/$release/release.bin"
done
jar cfm plugins/one.jar multi.mf -C classes .
for n in {2..6}; do cp plugins/one.jar "plugins/$n.jar"; done
cat >manifest <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: SharedJarProbe
Loader-Path: plugins
MANIFEST
jar c0fm app.jar manifest -C root .
"$reference" -jar app.jar >expected
"$cli" wasm --java-version "$version" app.jar -o app.wasm
mv plugins removed
mv app.jar removed/
"$cli" run app.wasm >actual
diff -u expected actual
grep -qx '6' actual
[[ $(grep -cx "release $version" actual) == 6 ]]
python3 - <<'PY'
from pathlib import Path
from struct import unpack_from
wasm = Path("app.wasm").read_bytes()
def leb(pos):
    value = shift = 0
    while True:
        b = wasm[pos]
        pos += 1
        value |= (b & 127) << shift
        if b < 128:
            return value, pos
        shift += 7
pos = 8
while pos < len(wasm):
    length, start = leb(pos + 1)
    end = start + length
    if wasm[pos] == 0:
        size, name = leb(start)
        if wasm[name:name+size] == b'unjw.resources.lz4.v1':
            pos = name + size
            break
    pos = end
else:
    raise AssertionError("missing resource section")
blocks, = unpack_from('<I', wasm, pos)
pos += 4
import zlib
shared = []
for block in range(blocks):
    length, = unpack_from('<I', wasm, pos + 1)
    checksum, = unpack_from('<I', wasm, pos + 13)
    if length == 131071 and checksum == zlib.crc32(b'ABCD' + bytes(131067)):
        shared.append(block)
    stored, = unpack_from('<I', wasm, pos + 9)
    pos += 17 + stored
size, = unpack_from('<I', wasm, pos)
pos += 4
limit = pos + size
assert len(shared) == 1, shared
keys = set()
max_refs = 0
duplicates = 0
while pos < limit:
    key, count = unpack_from('<QI', wasm, pos)
    duplicates += key in keys
    keys.add(key)
    refs = unpack_from(f'<{count}I', wasm, pos + 12)
    max_refs = max(max_refs, refs.count(shared[0]))
    pos += 12 + count * 4
print(f'{len(wasm)} Wasm bytes, {size} table bytes, {duplicates} duplicate tables')
# The resource store and JarFile may each have a table. Each table
# needs just one logical range, regardless of the number of loader URLs.
assert max_refs == 1, max_refs
assert pos == limit and limit <= end and not duplicates
PY
echo "PASS SharedJarProbe (Java $version)"
