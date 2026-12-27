#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
mkdir "$work/data"
echo '<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"><xs:element name="n" type="xs:integer"/></xs:schema>' >"$work/data/child.xsd"
sed 's/<xs:schema /<xs:schema targetNamespace="urn:child" /' "$work/data/child.xsd" >"$work/data/named.xsd"
jar cf "$work/data/data.jar" -C "$work/data" child.xsd -C "$work/data" named.xsd
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/XmlSchemaAccessProbe.java
jar cfe "$work/app.jar" XmlSchemaAccessProbe -C "$work/classes" .
if (($# == 0)); then set -- java; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    python3 - "$work" "$cli" "$java" <<'PY'
import functools, http.server, subprocess, sys, threading
work, cli, java = sys.argv[1:]
hits = []
class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args): pass
    def do_GET(self):
        hits.append(self.path)
        super().do_GET()
server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(Handler, directory=work+'/data'))
threading.Thread(target=server.serve_forever, daemon=True).start()
address = '127.0.0.1:%d'%server.server_port
http = 'http://'+address+'/'
def run(args):
    hits.clear()
    lines = subprocess.check_output(args, timeout=180, text=True).splitlines()
    return lines, hits.copy()
def guest(uri, protocol, allow):
    return run([cli,'run','--allow-dir',work+'/data::/data' if allow else '',
                '--allow-outgoing',address if allow else '',work+'/app.wasm','--',uri,protocol])
for base, protocol in [('file:/data/','file'),('jar:file:/data/data.jar!/','file'),(http,'http')]:
    uri = base.replace('file:/data/', 'file:'+work+'/data/')
    expected = run([java,'-jar',work+'/app.jar',uri,protocol])
    assert expected[0] == ['include ok','deny rejected','secure rejected','hint ok','deny-hint rejected',
                           'import ok','deny-import rejected','named ok','deny-named rejected',
                           'system rejected','override ok'], expected
    print(base, expected, flush=True)
    actual = guest(base,protocol,True)
    assert actual == expected, (actual,expected)
    denied, requests = guest(base,protocol,False)
    assert not requests and all(line.endswith(' rejected') for line in denied), (denied,requests)
denied, requests = guest('jar:'+http+'data.jar!/', 'all', True)
assert not requests and all(line.endswith(' rejected') for line in denied), (denied,requests)
PY
    echo "PASS XmlSchemaAccessProbe Java $release"
done
