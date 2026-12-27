#!/usr/bin/env bash
# Even an allowed network endpoint must not be contacted by Security.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/SecurityPropertiesProbe.java
jar cfe "$work/probe.jar" SecurityPropertiesProbe -C "$work/classes" .
python3 - "$work" <<'PY'
from pathlib import Path
import socket
import subprocess
import sys
import threading

work = Path(sys.argv[1])
cli = 'target/debug/unjw'
inputs = work / 'config'
inputs.mkdir()
app = work / 'app.wasm'
attempted = threading.Event()

# Accept and close immediately so even a mistaken HTTPS client cannot stall.
def observe(listener):
    while True:
        try:
            conn, _ = listener.accept()
        except OSError:
            return
        attempted.set()
        conn.close()

with socket.socket() as listener:
    listener.bind(('127.0.0.1', 0))
    listener.listen()
    endpoint = '127.0.0.1:' + str(listener.getsockname()[1])
    threading.Thread(target=observe, args=(listener,), daemon=True).start()
    def run(setting=None, *properties):
        args = [cli, 'run', '--allow-dir', f'{inputs}::/config', '--allow-outgoing', endpoint]
        if setting is not None:
            args.append('-Djava.security.properties=' + setting)
        result = subprocess.check_output([*args, *properties, app], timeout=30)
        if attempted.is_set():
            raise AssertionError(f'network access for {setting}')
        return result

    for version in ('8', '11', '17', '21', '25'):
        subprocess.run([cli, 'wasm', '--java-version', version, work / 'probe.jar', '-o', app], check=True)
        expected = run()
        for scheme in ('http', 'HTTPS'):
            url = f'{scheme}://{endpoint}/extra'
            for prefix in ('', '='):
                if run(prefix + url) != expected:
                    raise AssertionError(f'{version} {prefix}{url} changed settings')
                if run(prefix + '${remote}', '-Dremote=' + url) != expected:
                    raise AssertionError(f'{version} expanded remote setting changed defaults')
            if version == '25':
                # A remote URI must not accidentally resolve as a local filename.
                alias = inputs / (scheme + ':') / endpoint
                alias.mkdir(parents=True)
                (alias / 'extra').write_text('keystore.type=unexpected\n')
                for path in (url, '${remote}'):
                    (inputs / 'settings').write_text(f'include {path}\n')
                    if run('/config/settings', '-Dremote=' + url).splitlines() != [
                        b'java.lang.InternalError', b'java.nio.file.NoSuchFileException'
                    ]:
                        raise AssertionError('remote include was not rejected')
        print(f'PASS local security properties only (Java {version})', flush=True)
PY
