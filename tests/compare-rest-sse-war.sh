#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
javac --release 17 -cp "$api:$repo/jakarta/servlet/jakarta.servlet-api/6.1.0/jakarta.servlet-api-6.1.0.jar" \
    -d "$work/app/WEB-INF/classes" tests/rest/Api.java tests/fixtures/RestSseWarProbe.java
jar cf "$work/app.war" -C "$work/app" .
flags=()
if [[ ${1:-} == --component ]]; then flags+=(--wasi-http-component); fi
target/debug/unjw wasm --java-version 25 "${flags[@]}" "$work/app.war" -o "$work/app.wasm"
app=$work/app.wasm
python3 -u - "$app" <<'PYTHON'
import http.client, os, re, subprocess, sys, tempfile, time
args=["--listen","127.0.0.1:0"]
log=tempfile.TemporaryFile()
p=subprocess.Popen(["target/debug/unjw","run",*args,"--allow-incoming","127.0.0.1",sys.argv[1]],stdout=log,stderr=subprocess.STDOUT)
try:
    deadline=time.monotonic()+300
    while p.poll() is None and time.monotonic()<deadline:
        pattern=rb"Serving HTTP on http://127.0.0.1:(\d+)/"
        match=re.search(pattern,os.pread(log.fileno(),log.tell(),0))
        if match:
            port=int(match[1])
            break
        time.sleep(.1)
    else:
        raise RuntimeError("startup failed")
    def request(path="", status=200):
        c=http.client.HTTPConnection("127.0.0.1",port,timeout=20)
        c.request("GET","/api/feed"+path,headers={"Connection":"close"})
        r=c.getresponse()
        assert r.status==status,(path,r.status)
        return r
    with request("?wrap=yes",500) as r:
        assert r.headers.get_content_type()!="text/event-stream"
    with request() as r:
        assert r.headers.get_content_type()=="text/event-stream",r.headers
        assert r.headers["X-Filter"]=="seen"
        assert r.readline()==b"data: ready\n"
        assert r.readline()==b"\n"
        assert request("/publish").read()==b"sent 1"
        assert r.read()==b"event: notice\ndata: hello\n\n"
    with request() as r:
        assert r.readline()==b"data: ready\n"
        assert request("/overflow").read()==b"closed=true"
    with request("/later") as r:
        assert request("/publish").read()==b"sent 2"
        assert r.read()==b"event: notice\ndata: hello\n\n"
    print("PASS WAR SSE, deferred sends, overflow, filter headers and wrapper rejection")
    subprocess.run(["node","tests/fixtures/rest_sse_http2.mjs",str(port)],check=True,timeout=45)
except Exception:
    print(os.pread(log.fileno(),log.tell(),0).decode(errors="replace")[-2000:])
    raise
finally:
    if p.poll() is None:
        p.kill()
        p.wait()
    log.close()
PYTHON
