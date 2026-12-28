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
if [[ ${1:-} == --profile ]]; then
    UNJW_MEASURE_DIR="$work" cargo test --offline --locked --lib \
        size_profile::standalone_rest_code_sizes -- --ignored --nocapture
    exit
fi
target/debug/unjw wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
wc -c < "$work/app.wasm"
python3 -u - "$work" <<'PYTHON'
import http.client, select, socket, ssl, subprocess, sys, time
work = sys.argv[1]
def command(mode, grant):
    return ["target/debug/unjw","run","--allow-dir","","--allow-incoming",grant,work+"/app.wasm","--",mode]
for mode in ["http","tls"]:
    start=time.monotonic()
    p = subprocess.Popen(command(mode, "127.0.0.1"), stdout=subprocess.PIPE, text=True)
    try:
        assert select.select([p.stdout], [], [], 480)[0], "startup timeout"
        ready = p.stdout.readline().strip()
        assert ready.startswith("ready "), ready
        print(mode,"ready in",round(time.monotonic()-start,1),"seconds")
        port = int(ready.split()[1])
        context = ssl.create_default_context(cafile=work+"/server.pem")
        def request(path, data=None, chunked=False):
            c = (http.client.HTTPSConnection("127.0.0.1",port,timeout=25,context=context)
                 if mode=="tls" else http.client.HTTPConnection("127.0.0.1",port,timeout=25))
            c.request("GET" if data is None else "POST","/api/"+path,body=data,
                headers={"X-Tag":"probe"}, encode_chunked=chunked)
            response = c.getresponse()
            result = response.status, response.read(), response.headers
            c.close()
            return result
        status,body,headers=request("class/message","café".encode())
        assert (status,body)==(201,"café".encode()), (status,body)
        assert headers.get_all("X-Tag")==["one","two"], headers
        status,body,headers=request("class/empty")
        assert (status,body,headers.get("X-Tag"))==(202,b"","empty"), (status,body,headers)
        raw=bytes([0,128,255,1,2,3,4,5])
        status,body,headers=request("class/raw",raw)
        assert (status,body,headers.get_content_type())==(200,raw,"application/octet-stream"), (status,body,headers)
        limit=8 if mode=="tls" else 2*1024*1024
        assert request("class/raw",b"a"*(limit+1))[0]==413
        assert request("class/raw",iter([b"a"*limit,b"b"]),True)[0]==413
        assert request("class/received")[:2]==(200,b"1")
        print("PASS", mode, "response status, repeated headers, text, binary and body limits")
        for path,status,body in [("class/ping",200,"pong"),("hidden",404,""),
                ("class/inherited",200,"parent"),("class/shadowed",404,""),
                ("class/item/special",200,"exact"),("class/item/%E6%97%A5+a",200,"item:日+a"),
                ("class/item/41?q=a+b%2Bc",200,"42/a b+c/probe"),
                ("class/item/17",200,"18/default/probe"),
                ("count",200,"counter-1"),("count",200,"counter-2"),("class/stop",200,"stopped")]:
            code,content,_ = request(path)
            result = code,content.decode()
            assert result==(status,body), (path,result)
        assert p.wait(timeout=20)==0
        with socket.socket() as s:
            assert s.connect_ex(("127.0.0.1",port))!=0
        print("PASS",mode,"standalone listener, port conflict, explicit routes, singleton and stop")
    finally:
        if p.poll() is None:
            p.kill()
            p.wait()
assert subprocess.check_output(command("deny",""),text=True,timeout=480).strip()=="denied"
print("PASS standalone incoming denied")
PYTHON
