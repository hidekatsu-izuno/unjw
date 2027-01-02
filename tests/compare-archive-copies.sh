#!/usr/bin/env bash
# Distinct URLs must survive sharing, even for equal-length JARs with equal CRCs.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p boot/BOOT-INF/{lib,classes} plain
(cd boot && jar xf "$loader")
cat >Copies.java <<'JAVA'
import java.io.InputStream;
import java.net.URL;
import java.util.Enumeration;
public class Copies {
    public static void main(String[] args) throws Exception {
        Enumeration<URL> all = Copies.class.getClassLoader().getResources("choice.bin");
        while (all.hasMoreElements()) {
            URL item = all.nextElement();
            try (InputStream first = item.openStream(); InputStream second = item.openStream()) {
                System.out.println(first.read() + " " + first.read() + " " + second.read());
            }
        }
    }
}
JAVA
javac --release 17 -d plain Copies.java
cp plain/Copies.class boot/BOOT-INF/classes/
python3 - <<'PY'
import zipfile, zlib
from pathlib import Path
# The different bytes follow a shared prefix longer than the comparison buffer.
for name, value in [('a','58fbb7a9b2680392'), ('b','69176c4aa471a321'), ('d','3031323334353637')]:
    with zipfile.ZipFile(name+'.jar','w') as lib:
        lib.writestr(zipfile.ZipInfo('common.bin'), bytes([int(name == 'd')]) * 33000)
        lib.writestr(zipfile.ZipInfo('choice.bin'), bytes.fromhex(value))
a,b = [Path(n+'.jar').read_bytes() for n in 'ab']
assert a != b and len(a) == len(b) and zlib.crc32(a) == zlib.crc32(b)
d = Path('d.jar').read_bytes()
assert len(a) == len(d)
# The first chunk separates d. The remaining candidates differ after 32 KiB.
for name, data in zip('abcdef', (a,b,a,d,b,d)):
    Path(name+'.jar').write_bytes(data)
    Path('boot/BOOT-INF/lib/'+name+'.jar').write_bytes(data)
PY
printf 'Main-Class: Copies\nClass-Path: a.jar b.jar c.jar d.jar e.jar f.jar\n' >plain.mf
printf 'Main-Class: org.springframework.boot.loader.launch.JarLauncher\nStart-Class: Copies\n' >boot.mf
jar cfm plain.jar plain.mf -C plain .
jar c0fm boot.jar boot.mf -C boot .
printf '88 251 88\n105 23 105\n88 251 88\n48 49 48\n105 23 105\n48 49 48\n' >expected
for kind in plain boot; do
    "$reference" -jar "$kind.jar" >reference
    diff -u expected reference
    "$cli" run "$kind.jar" >actual
    diff -u reference actual
    echo "PASS $kind duplicate JARs and CRC collision"
done
# A copied nested member with stale metadata must still fail the ZIP read.
python3 - <<'PY'
from pathlib import Path
import zipfile, struct
data = bytearray(Path('boot.jar').read_bytes())
with zipfile.ZipFile('boot.jar') as jar:
    header = jar.getinfo('BOOT-INF/lib/c.jar').header_offset
name, extra = struct.unpack_from('<HH', data, header+26)
data[header+30+name+extra+30000] ^= 1
Path('stale.jar').write_bytes(data)
PY
if "$cli" wasm stale.jar -o stale.wasm >out 2>err; then
    echo 'A corrupt duplicate was accepted' >&2
    exit 1
fi
grep -qiE 'checksum|crc' err || { cat err >&2; exit 1; }
echo 'PASS corrupt nested duplicate rejected'
