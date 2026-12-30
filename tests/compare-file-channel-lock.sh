#!/usr/bin/env bash
# Compare the same lock ranges against a separate process holding POSIX locks.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) != Linux ]]; then echo "SKIP Linux file locks required"; exit 0; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/FileChannelLockProbe.java
jar cfe "$work/app.jar" FileChannelLockProbe -C "$work/classes" .
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
cli=$PWD/target/debug/unjw
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
python3 - "$work" "$java" "$cli" <<'PY'
import fcntl
import os
from pathlib import Path
import subprocess
import sys
import time

root = Path(sys.argv[1]).resolve()
java, cli = sys.argv[2:]

def run(name, command):
    folder = root / name
    folder.mkdir()
    core = subprocess.check_output(command, cwd=folder, timeout=90)
    os.link(folder / 'lock.bin', folder / 'hardlink.bin')
    with (folder / 'lock.bin').open('r+b') as owner:
        for start in (0, 20, 40):
            fcntl.lockf(owner, fcntl.LOCK_EX | fcntl.LOCK_NB, 8, start)
        with subprocess.Popen(command + ['contention'], cwd=folder, stdout=subprocess.PIPE) as proc:
            try:
                deadline = time.monotonic() + 90
                while not (folder / 'unlock.marker').exists():
                    if proc.poll() is not None or time.monotonic() >= deadline:
                        raise RuntimeError(f'{name} failed to reserve the locked range')
                    time.sleep(0.01)
                fcntl.lockf(owner, fcntl.LOCK_UN, 8, 0)
                contention, _ = proc.communicate(timeout=30)
                if proc.returncode:
                    raise RuntimeError(f'{name} exited with {proc.returncode}')
            finally:
                if proc.poll() is None:
                    proc.kill()
    return core + contention

(root / 'expected').write_bytes(run('jdk', [java, '-jar', root / 'app.jar']))
(root / 'actual').write_bytes(run('guest', [cli, 'run', '--allow-dir', f'{root}/guest::.', root / 'app.wasm', '--']))
PY
diff -u "$work/expected" "$work/actual"
echo "PASS FileChannel lock ranges and contention (Java $version)"
