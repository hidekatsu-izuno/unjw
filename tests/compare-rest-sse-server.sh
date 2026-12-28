#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
probe=RestSseServerProbe
if [[ ${1:-} == --broadcast ]]; then probe=RestSseBroadcastProbe; fi
javac --release 17 -cp "$api" -d "$work/classes" "tests/fixtures/$probe.java"
if [[ ${1:-} == --tls ]]; then
    bash tests/rmi-test-keys.sh "$work"
    openssl pkcs12 -in "$work/classes/server.p12" -passin pass:unjw-fixture -nokeys -out "$work/server.pem"
fi
jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
python3 -u - "$work/app.jar" "$probe" "${1:-}" "$work" <<'PYTHON'
from contextlib import closing
import http.client, select, socket, ssl, subprocess, sys, time
tls=sys.argv[3]=="--tls"
def connect():
    if tls:
        context=ssl.create_default_context(cafile=sys.argv[4]+"/server.pem")
        return http.client.HTTPSConnection("127.0.0.1",port,timeout=20,context=context)
    return http.client.HTTPConnection("127.0.0.1",port,timeout=20)
p=subprocess.Popen(["target/debug/unjw","run","--java-version","25","--allow-incoming","127.0.0.1",sys.argv[1],"--","tls" if tls else "http"],stdout=subprocess.PIPE,text=True)
try:
    assert select.select([p.stdout],[],[],240)[0]
    port=int(p.stdout.readline())
    broadcast=sys.argv[2]=="RestSseBroadcastProbe"
    root="/api/feed" if broadcast else "/api/events"
    def request(path):
        c=connect()
        c.request("GET",root+path)
        r=c.getresponse()
        assert r.status==200,r.status
        if path:
            data=r.read()
            c.close()
            return data
        assert r.headers.get_content_type()=="text/event-stream"
        return r
    def first():
        r=request("")
        block=[]
        while True:
            line=r.readline()
            assert line
            if line==b"\n":
                break
            block.append(line.decode().rstrip("\n"))
        assert block==["id: 42","event: first","retry: 17",": hello","data: 一","data: 二"],block
        return r
    if broadcast:
        with request("") as one,request("") as two:
            for r in (one,two):
                assert r.readline()==b"data: ready\n"
                assert r.readline()==b"\n"
            assert request("/publish")==b"2:0"
            for r in (one,two):
                assert r.read()==b"event: notice\ndata: hello\n\n"
        print("PASS SSE broadcaster, two subscribers and close notifications")
    else:
        for suffix,expected in [("/deny",403),("/after",200)]:
            c=connect()
            c.request("GET",root+suffix)
            response=c.getresponse()
            assert response.status==expected,(suffix,response.status)
            data=response.read()
            if expected==200:
                assert data==b"data: started\n\n",data
            c.close()
        with first() as r:
            assert request("/finish")==b"finished"
            assert r.read()==b"data: custom notice\n\ndata: last\n\n"
        assert request("/large")==b"data: "+b"abcd"*65536+b"\n\n"
        with first() as idle, closing(connect()) as slow:
            slow.connect()
            slow.sock.setsockopt(socket.SOL_SOCKET,socket.SO_RCVBUF,4096)
            slow.request("GET",root+"/slow")
            stream=slow.getresponse()
            assert stream.readline()==b"data: ready\n"
            start=time.monotonic()
            assert request("/stall")==b"closed=true"
            elapsed=time.monotonic()-start
            print("Stalled stream closed after",round(elapsed,2),"seconds")
            assert elapsed>=9.9,elapsed
            assert request("/finish")==b"finished"
            assert idle.read()==b"data: custom notice\n\ndata: last\n\n"
        with first() as r:
            assert request("/overflow")==b"closed=true"
        with first() as r:
            assert request("/finish")==b"finished"
            assert r.read()==b"data: custom notice\n\ndata: last\n\n"
    assert request("/stop")==b"stopped"
    assert p.wait(timeout=15)==0
    if not broadcast: print("PASS SSE streaming across requests, close, queue overflow and isolation")
finally:
    if p.poll() is None:
        p.kill()
        p.wait()
PYTHON
