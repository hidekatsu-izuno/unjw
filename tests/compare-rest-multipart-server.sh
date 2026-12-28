#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
if [[ ${1:-} == --war ]]; then
    sources=(tests/rest/Api.java tests/fixtures/{RestMultipartServerProbe,RestPartWriterResource}.java)
    javac --release 17 -cp "$api" -d "$work/app/WEB-INF/classes" "${sources[@]}"
    jar cf "$work/app.war" -C "$work/app" .
    target/debug/unjw compile --java-version 25 "$work/app.war" -o "$work/app.wasm"
    app=$work/app.wasm
else
    javac --release 17 -cp "$api" -d "$work/classes" tests/fixtures/RestMultipartServerProbe.java
    jar cfe "$work/app.jar" RestMultipartServerProbe -C "$work/classes" .
    app=$work/app.jar
fi
python3 -u - "$app" <<'PYTHON'
from email.parser import BytesParser
from email.policy import default
import http.client, os, re, subprocess, sys, tempfile, time
war=sys.argv[1].endswith(".wasm")
args=["--listen","127.0.0.1:0"] if war else ["--java-version","25"]
log=tempfile.TemporaryFile()
p=subprocess.Popen(["target/debug/unjw","run",*args,"--allow-incoming","127.0.0.1",sys.argv[1]],stdout=log,stderr=subprocess.STDOUT)
try:
    deadline=time.monotonic()+300
    while p.poll() is None and time.monotonic()<deadline:
        pattern=rb"Serving HTTP on http://127.0.0.1:(\d+)/" if war else rb"(?m)^(\d+)$"
        match=re.search(pattern,os.pread(log.fileno(),log.tell(),0))
        if match:
            port=int(match[1])
            break
        time.sleep(.1)
    else:
        raise RuntimeError("startup failed")
    def send(data=None,media="multipart/form-data;boundary=XYZ",path=""):
        c=http.client.HTTPConnection("127.0.0.1",port,timeout=30)
        if data is None:
            c.request("GET","/api/upload/stop")
        else:
            c.request("POST","/api/upload"+path,data,headers={"Content-Type":media,"X-Input":"seen"})
        r=c.getresponse()
        result=r.status,r.headers,r.read()
        c.close()
        return result
    body=(b'--XYZ\r\nContent-Disposition: form-data; name="txt"\r\n\r\nhello\r\n'
          b'--XYZ\r\nContent-Disposition: form-data; name="file"; filename="image.bin"\r\n'
          b'Content-Type: application/octet-stream\r\n\r\n\xff\0x\r\n--XYZ--\r\n')
    def check_parts(path):
        status,headers,result=send(body,path=path)
        assert status==200,(status,result)
        assert len(headers.get_all("Content-Type"))==1,headers
        parsed=BytesParser(policy=default).parsebytes(b"Content-Type: "+headers["Content-Type"].encode()+b"\r\n\r\n"+result)
        txt,upload=parsed.iter_parts()
        assert txt.get_payload(decode=True)==b"hello"
        assert upload.get_filename()=="image.bin"
        assert upload.get_payload(decode=True)==b"\xff\0x"
    check_parts("")
    named=body.replace(b'\r\n\r\nhello',b'\r\nContent-Type: text/plain;charset=ISO-8859-1\r\n\r\ncaf\xe9').replace(
        b'--XYZ--',b'--XYZ\r\nContent-Disposition: form-data; name="raw"\r\n\r\n\xff\r\n--XYZ--')
    status,headers,result=send(named,path="/named")
    assert (status,result)==(200,"café:255:image.bin:absent".encode()), (status,result)
    status,headers,result=send(b"txt=first+one&txt=second","application/x-www-form-urlencoded","/form")
    assert (status,result)==(200,b"first one:-"),(status,result)
    assert send(body[:-10])[0]==400
    assert send(body,"text/plain")[0]==415
    check_parts("/list")
    if war:
        assert send(b"ok","application/probe","/writer/echo")[2]==b"seen:ok"
        assert send(b"bad","text/plain","/writer/echo")[0]==415
        assert send(b"default","text/plain","/writer/fallback")[2]==b"default"
        status,headers,result=send(b"", "text/plain", "/writer/direct")
        assert (status,result,headers["X-Provider"])==(200,b"direct","written"),(status,result,headers)
        status,headers,result=send(b"", "text/plain", "/writer/response")
        assert (status,result)==(201,b"response"),(status,result)
        assert headers.get_all("Content-Type")==["application/probe"],headers
        assert headers["X-Provider"]=="written" and headers["X-Original"]=="original",headers
        status,headers,result=send(b"", "text/plain", "/writer")
        assert status==200,(status,result)
        parsed=BytesParser(policy=default).parsebytes(b"Content-Type: "+headers["Content-Type"].encode()+b"\r\n\r\n"+result)
        message,=parsed.iter_parts()
        assert message.get_content_type()=="application/probe"
        assert message.get_payload(decode=True)==b"custom"
    if not war:
        assert send(b"x"*1025)[0]==413
        assert send()[2]==b"stopped"
        assert p.wait(timeout=30)==0
    print("PASS", "WAR" if war else "standalone", "multipart upload, response, named fields and framing")
except Exception:
    print(os.pread(log.fileno(),log.tell(),0).decode(errors="replace")[-2000:])
    raise
finally:
    if p.poll() is None:
        p.kill()
        p.wait()
    log.close()
PYTHON
