#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
javac --release 17 -cp "$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/*" \
    -d "$work/web/WEB-INF/classes" tests/fixtures/LocalWorkServlet.java
jar cf "$work/web.war" -C "$work/web" .
target/debug/unjw wasm --java-version 25 "$work/web.war" -o "$work/web.wasm"
python3 -u - "$work" <<'PY'
import http.client, pathlib, re, subprocess, sys, time
work = pathlib.Path(sys.argv[1])
host = '127.0.0.1'
for source in ('localhost', None):
    args = ['target/debug/unjw','run','--listen',host+':0','--allow-outgoing','']
    if source:
        args.extend(['--allow-incoming',source])
    log = work/'log'
    with log.open('w') as output:
        server = subprocess.Popen([*args,work/'web.wasm'],stdout=output,stderr=output)
        try:
            deadline = time.monotonic() + 120
            while server.poll() is None and time.monotonic() < deadline:
                match = re.search(r'Serving HTTP on http://127\.0\.0\.1:(\d+)', log.read_text())
                if match: break
                time.sleep(.05)
            else: raise AssertionError(log.read_text())
            for peer in ('127.0.0.2',host):
                conn = http.client.HTTPConnection(host,int(match[1]),timeout=15,source_address=(peer,0))
                denied = source is not None and peer != host
                try:
                    conn.request('GET','/local?id=1', headers={'X-Forwarded-For':host})
                    res = conn.getresponse()
                    assert not denied and res.status == 200 and res.read(), (peer, res.status)
                except (http.client.RemoteDisconnected, ConnectionResetError, BrokenPipeError):
                    if not denied: raise
                finally:
                    conn.close()
            print('PASS --listen, peer filter',source)
        finally:
            server.terminate()
            server.wait(20)
PY
