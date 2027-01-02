#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -d "$work" tests/fixtures/NetworkDirectionsProbe.java
jar cfe "$work/app.jar" NetworkDirectionsProbe -C "$work" NetworkDirectionsProbe.class
target/debug/unjw wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
python3 -u - "$work" <<'PY'
import json, pathlib, select, socket, subprocess, sys, time
root = pathlib.Path(sys.argv[1])
host = '127.0.0.1'
with socket.socket() as sink:
    sink.bind((host, 0))
    sink.listen()
    dest = sink.getsockname()[1]
    def check(mode, incoming, outgoing, bind, connect, source=False, config=False):
        with socket.socket() as reservation:
            reservation.bind((host, 0))
            port = reservation.getsockname()[1]
        flags = []
        for value in incoming:
            flags += ['--allow-incoming', value.format(port=port, dest=dest)]
        for value in outgoing:
            flags += ['--allow-outgoing', value.format(port=port, dest=dest)]
        if config:
            path = root/'unjw.config.json'
            path.write_text(json.dumps({'run': {'args': flags}}))
            flags = ['--', '--config', str(path)]
        log = root/'stdout'
        with log.open('w') as out:
            proc = subprocess.Popen(['target/debug/unjw','run',*flags,root/'app.wasm','--',mode,str(port),str(dest)],stdout=out)
            try:
                end = time.monotonic() + 120
                while proc.poll() is None and len(log.read_text().splitlines()) < 2 and time.monotonic() < end:
                    time.sleep(.03)
                expected = ['out '+str(connect).lower(), 'ready' if bind else 'denied']
                assert log.read_text().splitlines() == expected, (mode,flags,log.read_text(),expected)
                assert bool(select.select([sink],[],[],0)[0]) == connect
                if connect:
                    sink.accept()[0].close()
                if bind:
                    if source:
                        with socket.create_connection((host, port), 5, ('127.0.0.2',0)) as bad:
                            try: assert not bad.recv(1), 'disallowed peer reached application'
                            except ConnectionResetError: pass
                    with socket.create_connection((host, port), 5) as good:
                        assert good.recv(1) == b'A'
                assert proc.wait(10) == 0
                print('PASS', mode, incoming, outgoing)
            finally:
                if proc.poll() is None:
                    proc.kill()
                    proc.wait()
    for mode in ('classic','nio','inet'):
        check(mode,['localhost:{port}','127.0.0.2:{dest}'],[''],True,False,True,mode=='nio')
    check('classic',[],[''],True,False)
    check('classic',[''],[],False,True)
    check('classic',['localhost:{dest}'],['localhost:{dest}'],False,True)
    check('classic',['127.0.0.0/8',''],['127.0.0.0/8',''],False,False)
PY
