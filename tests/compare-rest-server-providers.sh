#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
probe=RestServerProvidersProbe
params=tests/fixtures/RestParameterResource.java
if [[ ${1:-} == --war ]]; then
    javac --release 17 -cp "$api" -d "$work/app/WEB-INF/classes" tests/rest/Api.java "$params" tests/fixtures/RestInjectionResource.java
    jar cf "$work/app.war" -C "$work/app" .
    target/debug/unjw wasm --java-version 25 "$work/app.war" -o "$work/app.wasm"
    app=$work/app.wasm
else
    annotations="$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"
    javac --release 17 -cp "$api:$annotations" -d "$work/classes" "tests/fixtures/$probe.java" "$params" tests/fixtures/RestInjectionResource.java
    jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
    app=$work/app.jar
fi
python3 -u - "$app" <<'PYTHON'
import http.client, os, re, subprocess, sys, tempfile, time
war=sys.argv[1].endswith(".wasm")
args=["--listen","127.0.0.1:0"] if war else ["--java-version","25"]
log=tempfile.TemporaryFile()
p=subprocess.Popen(["target/debug/unjw","run",*args,"--allow-incoming","127.0.0.1",sys.argv[1]],stdout=log,stderr=subprocess.STDOUT)
try:
    deadline=time.monotonic()+240
    pattern=rb"Serving HTTP on http://127.0.0.1:(\d+)/" if war else rb"(?m)^(\d+)$"
    while p.poll() is None and time.monotonic()<deadline:
        match=re.search(pattern,os.pread(log.fileno(),log.tell(),0))
        if match:
            port=int(match[1])
            break
        time.sleep(.1)
    else:
        raise AssertionError(os.pread(log.fileno(),log.tell(),0)[-2000:])
    def request(path, status, expected, writer=None, media=None, body=None, content="application/example", accept="*/*", cookie="guest"):
        c=http.client.HTTPConnection("127.0.0.1",port,timeout=15)
        c.request("GET" if body is None else "POST",("/api" if path.startswith("/injection/") else "/api/messages")+path,body=body,
                  headers={"Accept":accept,"Content-Type":content,"X-Input":"received","Cookie":"other=2; tag="+cookie})
        r=c.getresponse()
        data=r.read()
        assert (r.status,data,r.headers["X-Writer"])==(status,expected,writer),(path,r.status,data,r.headers.items())
        if path=="/variant-choice":
            assert {v.strip().lower() for v in r.headers["Vary"].split(",")}=={"accept","accept-language","accept-encoding"},r.headers
        if path=="/conditional":
            assert r.headers["ETag"]=='"v1"',r.headers
        if media:
            assert r.headers.get_all("Content-Type")==[media],r.headers
        chain=("fresh" if body is None else "same") if path in ("/chain","/bound/both","/bound/one","/decorated/chain") else None
        if path=="/filter" and status==200:
            chain="same"
        if path=="/filter" and status in (200,403):
            assert r.headers["X-Guard"]==("GET/403" if body is None else "POST/200"),r.headers
        assert r.headers["X-Ordered"]==("yes" if path.startswith("/decorated") else None),r.headers
        assert r.headers["X-Chain"]==chain,(path,r.headers.items())
        if path=="/response":
            assert r.headers["X-Original"]=="intact"
        c.close()
    request("/defaults",200,b"1:0")
    request("/convert/item?n=8&l=given",200,b"converted-item:converted-default:given:converted-received:9")
    request("/defaults",200,b"1:0")
    request("/convert/item?n=1",200,b"converted-item:converted-default:lazy:converted-received:2")
    request("/defaults",200,b"1:1")
    request("/convert/conflict",409,b"conflict")
    request("/convert/bad",404,b"")
    request("/convert/item?q=bad",404,b"")
    request("/params;m=a%3Bb;m=c+d?x=d%2Be+f",200,b"[a;b, c+d]:a%3Bb:converted-guest:d%2Be+f:d+e f")
    request("/params",400,b"",cookie="bad")
    request("/primitive",200,b"n=0")
    request("/primitive?n=8",200,b"n=9")
    request("/many?n=2&n=3&n=2",200,b"[3, 4, 3]")
    request("/many",200,b"[4]")
    form="application/x-www-form-urlencoded"
    request("/spelling/a%2b%3Bb;extra=1",200,b"a%2b%3Bb:a+;b")
    request("/span/%F0%9F%98%80-%e7%8c%AB%2B-end;m=v%3D?x=a+b",200,b"%e7%8c%AB%2B:a+b:v%3D")
    request("/encoded/%61?x=%62",200,b"%61:%62:%63+x",body=b"s=%63+x",content=form)
    request("/wire?s=query",200,b"a%2bb+x:a+b x:[a%2bb+x, z, %26%3D]",
            body=b"%73=a%2bb+x&s=z&s=%26%3D",content=form)
    request("/wire",400,b"",body=b"s=%ZZ",content=form)
    request("/fields?n=99&tag=ignored",200,b"converted-a+b:[2, 3, 2]:first value:7",
            body=b"tag=a%2Bb&n=1&s=first+value&n=2&s=second&count=7&n=1",content=form)
    request("/fields",200,b"converted-none:[5]:null:0",body=b"",content=form)
    request("/fields",200,"converted-café:[5]:null:0".encode(),body=b"tag=caf%E9",content=form+";charset=ISO-8859-1")
    request("/fields",400,b"",body=b"n=no",content=form)
    request("/fields",400,b"",body=b"tag=bad",content=form)
    request("/fields",400,b"",body=b"tag=%ZZ",content=form)
    request("/fields",409,b"conflict",body=b"tag=conflict",content=form)
    request("/fields",415,b"",body=b"tag=bad",content="text/plain")
    request("/plain/label?n=7",200,b"label:7")
    request("/injection/a?n=1&n=2",200,b"converted-a:converted-other:converted-received:[2, 3]:converted-guest")
    request("/injection/copy/c?tag=next&n=5",200,b"converted-c:converted-next:converted-received:[6]:converted-custom",cookie="custom")
    request("/injection/nested/b?tag=ok",200,b"converted-b:converted-ok:converted-received:[]:converted-guest:converted-ok")
    request("/injection/%61?tag=a+b",200,b"converted-%61:converted-a b:converted-received:[]:converted-guest")
    request("/injection/scope/%61?tag=a+b",200,b"converted-%61:converted-a b:a+b")
    request("/injection/bean/a?tag=a+b",200,b"converted-a b:converted-a+b")
    request("/injection/bad",404,b"")
    request("/injection/ok?tag=bad",404,b"")
    request("/injection/ok?n=bad",404,b"")
    request("/injection/ok",400,b"",cookie="bad")
    request("/injection/conflict",409,b"conflict")
    if war:
        print("PASS WAR converters, constructor, inherited field, setter, nested bean and defaults")
        sys.exit(0)
    request("",200,b"singledirect","single1","application/example")
    request("/response",201,b"singleresponse","single2","application/example")
    request("/other",200,b"otherother","other1","text/plain")
    request("",200,b"singlereceived:2:hello","single3","application/example",body=b"hello")
    request("",415,b"",body=b"wrong",content="image/png")
    request("/text",200,"café".encode(),body=b"caf\xe9",content="text/plain;charset=ISO-8859-1")
    request("/text",400,b"",body=b"x",content="invalid")
    request("/bytes",200,b"\0\xff",body=b"\0\xff")
    request("/negotiated",406,b"",accept="image/png")
    request("/negotiated",200,b"otherselected","other2","text/plain",accept="application/example;q=0.1, text/plain")
    request("/negotiated",200,b"singleselected","single4","application/example",accept="text/plain;q=0, */*")
    request("/limited",415,b"",body=b"x")
    request("/limited",200,b"hello",body=b"hello",content="text/plain")
    request("/variant",200,b"plain",media="text/plain",accept="text/plain")
    request("/variant",200,b"42",media="application/json",accept="text/plain;q=0.4,application/json")
    request("/variant",406,b"",accept="image/png")
    request("/variant/item",200,b"item:hello",media="text/plain",body=b"hello",content="text/plain")
    request("/variant/item",200,b"\x00\xff",media="application/octet-stream",body=b"\x00\xff",content="application/octet-stream")
    request("/variant/item",415,b"",body=b"x",content="image/png")
    request("/variant/item",406,b"",body=b"x",content="text/plain",accept="application/octet-stream")
    request("/chain",200,b"[write:prefix:read:test]",body=b"test",content="text/plain")
    request("/chain",200,b"[write:prefix:new]")
    request("/bound/both",200,b"[both:write:prefix:inherited]")
    request("/bound/one",200,b"[write:prefix:one]",cookie="second")
    request("/extra",200,b"unbound")
    request("/decorated",202,b"200:ok!",media="text/plain")
    request("/decorated/chain",202,b"[write:prefix:200:ok]!",media="text/plain")
    request("/decorated/empty",202,b"204:null!",media="text/plain")
    request("/decorated/exception",202,b"409:error!",media="text/plain")
    request("/capture/a%2bb%e3%81%82;v=one%3Btwo;v=a+b",200,"a%2bb%e3%81%82/a+bあ".encode())
    request("/group/p-a%2bb%e3%81%82-end",200,b"a%2bb%e3%81%82")
    request("/context/one",200,b"GET:one:one:guest")
    request("/context/two",200,b"GET:two:two:next",cookie="next")
    request("/conditional",304,b"")
    request("/conditional",412,b"",body=b"")
    request("/dates",412,b"")
    request("/variant-choice",200,b"selected",media="text/plain")
    request("/early",403,b"early",media="text/plain")
    request("/rewrite",200,b"one two",body=b"",content="text/plain")
    request("/base",200,b"three")
    request("/filter",403,b"blocked",media="text/plain")
    request("/filter",200,b"[write:prefix:filtered:passed:read:new:test]",body=b"xtest",content="text/plain")
    request("/filter",403,b"blocked",media="text/plain")
    request("/filter",413,b"",body=b"xlarge",content="text/plain")
    request("/filter",200,b"[write:prefix:filtered:passed:read:new:"+b"a"*1020+b"]",body=b"x"+b"a"*1020,content="text/plain")
    request("/filter",200,b"[write:prefix:filtered:passed:read:new:again]",body=b"xagain",content="text/plain")
    request("/chain",200,b"[write:prefix:read:after]",body=b"after",content="text/plain")
    request("/bound/both",200,b"[both:write:prefix:inherited]")
    request("/latin",200,b"caf\xe9")
    request("/error",500,b"")
    request("/stop",200,b"stopped")
    assert p.wait(timeout=15)==0
    print("PASS registered readers and writers, media selection, state, header changes and failure")
except Exception:
    print(os.pread(log.fileno(),log.tell(),0)[-4096:].decode(errors="replace"),file=sys.stderr)
    raise
finally:
    if p.poll() is None:
        p.kill()
        p.wait()
    log.close()
PYTHON
