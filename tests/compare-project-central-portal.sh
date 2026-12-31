#!/usr/bin/env bash
# Sign with a disposable keyring and exercise only a local HTTPS server.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
work=$(mktemp -d)
export GNUPGHOME="$work/gpg"
trap 'gpgconf --kill gpg-agent || true; rm -rf "$work"' EXIT
cd "$work"
mkdir -m 700 "$GNUPGHOME"
mkdir -p src/main/java
echo '/** A small example. */ public class Library {}' >src/main/java/Library.java
echo '{"project":{"name":"lib","groupId":"org.demo","version":"1"}}' >unjw.config.json
if "$cli" publish --central --offline --dry-run 2>err; then exit 1; fi
grep -F 'project.pom' err
cat >unjw.config.json <<'JSON'
{"publish":{"args":["--central"]},"project":{"name":"lib","groupId":"org.demo","version":"1","pom":{
  "description":"Demo & <library>","url":"https://example.org",
  "licenseName":"MIT","licenseUrl":"https://opensource.org/license/mit",
  "developerName":"Example","developerEmail":"example@example.org",
  "scmUrl":"https://example.org/source","scmConnection":"scm:git:https://example.org/source.git",
  "scmDeveloperConnection":"scm:git:ssh://example.org/source.git"
}}}
JSON
gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Test <test@example.invalid>' rsa2048 sign 1d
"$cli" publish -- --offline --dry-run --signing-key test@example.invalid --bundle release.zip
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj '/CN=localhost' \
    -addext 'subjectAltName=IP:127.0.0.1' -keyout key.pem -out cert.pem 2>/dev/null
SSL_CERT_FILE="$work/cert.pem" CENTRAL_USERNAME=test CENTRAL_PASSWORD=password python3 - "$cli" <<'PY'
from http.server import BaseHTTPRequestHandler, HTTPServer
from threading import Thread
from pathlib import Path
from xml.etree import ElementTree as ET
import hashlib, io, ssl, subprocess, sys, zipfile

prefix = 'org/demo/lib/1/lib-1'
def verify(bundle):
    with zipfile.ZipFile(bundle) as archive:
        assert len(archive.namelist()) == 24
        for ext in ['.jar','.pom','-sources.jar','-javadoc.jar']:
            path = prefix+ext
            data = archive.read(path)
            if ext == '.pom':
                root = ET.fromstring(data)
                assert root.findtext('{*}description') == 'Demo & <library>'
                for tag in ['licenses','developers','scm','url','name']:
                    assert root.find('{*}'+tag) is not None
            for algorithm in ['md5','sha1','sha256','sha512']:
                assert archive.read(path+'.'+algorithm).decode() == hashlib.new(algorithm,data).hexdigest()
            Path('signature.asc').write_bytes(archive.read(path+'.asc'))
            subprocess.run(['gpg','--batch','--verify','signature.asc','-'],input=data,check=True,stderr=subprocess.PIPE)
verify('release.zip')
api = '/api/v1/publisher'
repo = '/repository/maven-snapshots/org/demo/lib/'
store = {}
calls = []
class Handler(BaseHTTPRequestHandler):
    def log_message(self,*args):
        pass
    def respond(self,code,body=b''):
        self.send_response(code)
        self.send_header('Content-Length',str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def do_GET(self):
        assert self.headers['Authorization']=='Basic dGVzdDpwYXNzd29yZA=='
        assert self.path.startswith(repo)
        self.respond(200 if self.path in store else 404,store.get(self.path,b''))
    def do_PUT(self):
        assert self.headers['Authorization']=='Basic dGVzdDpwYXNzd29yZA=='
        assert self.path.startswith(repo)
        if 'maven-metadata.xml' not in self.path:
            assert self.path not in store and self.headers['If-None-Match']=='*'
        store[self.path]=self.rfile.read(int(self.headers['Content-Length']))
        self.respond(201)
    def do_POST(self):
        assert self.headers['Authorization']=='Bearer dGVzdDpwYXNzd29yZA=='
        calls.append((self.command,self.path))
        if self.path == api+'/upload?publishingType=USER_MANAGED':
            boundary=self.headers['Content-Type'].split('boundary=')[1].encode()
            data=self.rfile.read(int(self.headers['Content-Length']))
            head,data=data.split(b'\r\n\r\n',1)
            assert b'name="bundle"; filename="central-bundle.zip"' in head and b'application/octet-stream' in head
            assert head.startswith(b'--'+boundary)
            end=b'\r\n--'+boundary+b'--\r\n'
            assert data.endswith(end)
            verify(io.BytesIO(data[:-len(end)]))
            self.respond(201,b'stage-1')
        elif self.path == api+'/status?id=stage-1':
            self.respond(200,b'{"deploymentState":"VALIDATED"}')
        elif self.path == api+'/status?id=bad':
            self.respond(200,b'{"deploymentState":"FAILED","errors":{"lib":["invalid"]}}')
        elif self.path == api+'/deployment/stage-1':
            self.respond(204)
        else:
            self.respond(400)
    do_DELETE=do_POST

server=HTTPServer(('127.0.0.1',0),Handler)
ctx=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
ctx.load_cert_chain('cert.pem','key.pem')
server.socket=ctx.wrap_socket(server.socket,server_side=True)
Thread(target=server.serve_forever,daemon=True).start()
def run(*args,ok=True):
    result=subprocess.run([sys.argv[1],'publish','--central','--central-url',f'https://127.0.0.1:{server.server_port}',*args],capture_output=True,timeout=60)
    assert (result.returncode == 0)==ok,(args,result.stdout,result.stderr)
    return result.stdout
assert b'stage-1' in run()
assert len(calls)==1
assert b'VALIDATED' in run('--status','stage-1')
assert b'invalid' in run('--status','bad',ok=False)
run('--release','stage-1')
run('--drop','stage-1')
assert calls[-2:]==[('POST',api+'/deployment/stage-1'),('DELETE',api+'/deployment/stage-1')]
for i in (1,2):
    run('--version','2-SNAPSHOT')
    meta=ET.fromstring(store[repo+'2-SNAPSHOT/maven-metadata.xml'])
    assert meta.findtext('versioning/snapshot/buildNumber')==str(i)
assert len([p for p in store if p.endswith('.jar')])==2
server.shutdown()
PY
echo 'PASS Central Portal signed bundle, validation, release, drop and SNAPSHOTs on loopback'
