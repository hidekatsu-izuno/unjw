#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
javac --release 17 -cp "$api" -d "$work/classes" tests/fixtures/RestServerProbe.java
bash tests/rmi-test-keys.sh "$work"
openssl pkcs12 -in "$work/classes/server.p12" -passin pass:unjw-fixture -nokeys -out "$work/server.pem"
jar cfe "$work/app.jar" RestServerProbe -C "$work/classes" .
target/debug/unjw wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
python3 -u - "$work" <<'PYTHON'
import http.client, select, socket, ssl, subprocess, sys
work = sys.argv[1]
def command(mode, grant):
    return ["target/debug/unjw","run","--allow-dir","","--allow-incoming",grant,work+"/app.wasm","--",mode]
for mode in ["http","tls"]:
    p = subprocess.Popen(command(mode, "127.0.0.1"), stdout=subprocess.PIPE, text=True)
    try:
        assert select.select([p.stdout], [], [], 120)[0], "startup timeout"
        ready = p.stdout.readline().strip()
        assert ready.startswith("ready "), ready
        port = int(ready.split()[1])
        context = ssl.create_default_context(cafile=work+"/server.pem")
        for path,status,body in [("class/ping",200,"pong"),("hidden",404,""),
                ("count",200,"counter-1"),("count",200,"counter-2"),("class/stop",200,"stopped")]:
            c = (http.client.HTTPSConnection("127.0.0.1",port,timeout=15,context=context)
                 if mode=="tls" else http.client.HTTPConnection("127.0.0.1",port,timeout=15))
            c.request("GET","/api/"+path)
            response = c.getresponse()
            result = response.status, response.read().decode()
            c.close()
            assert result==(status,body), (path,result)
        assert p.wait(timeout=20)==0
        with socket.socket() as s:
            assert s.connect_ex(("127.0.0.1",port))!=0
        print("PASS",mode,"standalone listener, port conflict, explicit routes, singleton and stop")
    finally:
        if p.poll() is None:
            p.kill()
            p.wait()
assert subprocess.check_output(command("deny",""),text=True,timeout=120).strip()=="denied"
print("PASS standalone incoming denied")
PYTHON
