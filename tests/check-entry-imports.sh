#!/usr/bin/env bash
# Guard the runtime imports of the smallest CLI and servlet applications.
set -euo pipefail
cd "$(dirname "$0")/.."
export LC_ALL=C
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/web/WEB-INF"
echo 'public class Main { public static void main(String[] args) {} }' >"$work/Main.java"
javac --release 8 -Xlint:-options "$work/Main.java"
jar cfe "$work/main.jar" Main -C "$work" Main.class
echo '<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.0"/>' >"$work/web/WEB-INF/web.xml"
jar cf "$work/empty.war" -C "$work/web" .

# Smaller sets are welcome. Check new host adapters by name even if the
# total number of imports has fallen.
for app in main.jar empty.war; do
    "$cli" wasm --java-version 25 "$work/$app" -o "$work/$app.wasm"
    wasm-dis --all-features "$work/$app.wasm" -o "$work/$app.wat"
    awk -F'"' '/^ *\(import "unjw:archive-runtime"/ {print $4}' "$work/$app.wat" |
        sort -u >"$work/actual"
    test -s "$work/actual"
    awk -v app="$app" '$1 == app || $1 == "both" {print $2}' tests/fixtures/entry-imports.txt |
        sort -u >"$work/allowed"
    comm -13 "$work/allowed" "$work/actual" >"$work/added"
    if [[ -s "$work/added" ]]; then
        echo "Unexpected runtime imports in $app" >&2
        cat "$work/added" >&2
        exit 1
    fi
    if [[ $app == main.jar ]] && grep -E '^ *\(import .*\b(jakarta|javax)/servlet/' "$work/$app.wat"; then
        echo 'Servlet dispatch imported by empty CLI' >&2
        exit 1
    fi
    echo "PASS $app ($(wc -l <"$work/actual") runtime imports)"
done

# The embedded loader must consume the same dependency it inspected.
# Watch both open and close so Linux cannot coalesce adjacent opens.
if [[ $(uname -s) == Linux ]]; then
    python3 - "$cli" "$work" <<'PY'
import ctypes
import os
from pathlib import Path
import struct
import subprocess
import sys

cli, work = sys.argv[1], Path(sys.argv[2])
core = (work / 'main.jar.wasm').read_bytes()
dep = work / 'dep.wasm'
dep.write_bytes(core[:8])  # valid empty core module
libc = ctypes.CDLL(None, use_errno=True)
fd = libc.inotify_init1(os.O_NONBLOCK)
if fd < 0 or libc.inotify_add_watch(fd, os.fsencode(dep), 0x30) < 0:
    raise OSError(ctypes.get_errno(), 'inotify')
marker = b'unjw.vm-launch-properties'
for extra in (b'', bytes([0, len(marker) + 1, len(marker)]) + marker):
    app = work / 'app.wasm'
    app.write_bytes(core + extra)
    subprocess.run([cli, 'run', '--module', f'dep={dep}', app], check=True)
    events = struct.iter_unpack('iIII', os.read(fd, 4096))
    opens = sum(mask == 0x20 for _, mask, _, _ in events)
    if opens != 1:
        sys.exit(f'Expected one dependency open, got {opens}')
os.close(fd)
print('PASS single dependency read with and without launch properties')
PY
fi
