"""Run via tools/low-load with a Java 17+ JDK on PATH."""
import hashlib
import http.client
import json
import os
from pathlib import Path
import re
import ssl
import subprocess
import sys
import tempfile
import time

cli = Path(os.getenv('UNJW_CLI', 'target/debug/unjw')).resolve()
repo = Path(os.getenv('MAVEN_REPO_LOCAL', Path.home()/'.m2/repository'))
legacy = '--legacy' in sys.argv
if legacy:
    sys.argv.remove('--legacy')
version = '9.0.118' if legacy else '11.0.27'
tomcat = repo/f'org/apache/tomcat/embed/tomcat-embed-core/{version}/tomcat-embed-core-{version}.jar'


def run(*args):
    subprocess.run(args, cwd=p, check=True)


def request(name, path):
    ctx = ssl.create_default_context(cafile=str(p/'server.pem'))
    if name:
        ctx.load_cert_chain(p/(name+'.pem'), p/(name+'.key'))
    conn = http.client.HTTPSConnection('127.0.0.1', port, context=ctx, timeout=30)
    try:
        conn.request('GET', path, headers={'X-SSL-Client-Cert':'alice', 'Authorization':'Basic YTpi'})
        resp = conn.getresponse()
        return resp.status, resp.read().decode()
    finally:
        conn.close()


with tempfile.TemporaryDirectory() as work:
    p = Path(work)
    classes = p/'web/WEB-INF/classes'
    classes.mkdir(parents=True)
    fixture = Path('tests/fixtures/ServletClientCertProbe.java').read_text()
    if legacy:
        fixture = fixture.replace('jakarta.servlet', 'javax.servlet')
    (p/'ServletClientCertProbe.java').write_text(fixture)
    run('javac', '--release', '17', '-cp', tomcat, '-d', classes, 'ServletClientCertProbe.java')
    (classes.parent/'web.xml').write_text("""<web-app xmlns="https://jakarta.ee/xml/ns/jakartaee" version="6.1">
  <servlet><servlet-name>probe</servlet-name><servlet-class>ServletClientCertProbe</servlet-class></servlet>
  <servlet-mapping><servlet-name>probe</servlet-name><url-pattern>/*</url-pattern></servlet-mapping>
  <security-constraint>
    <web-resource-collection><web-resource-name>private</web-resource-name><url-pattern>/private</url-pattern></web-resource-collection>
    <auth-constraint><role-name>reader</role-name></auth-constraint>
  </security-constraint>
  <login-config><auth-method>CLIENT-CERT</auth-method></login-config>
  <security-role><role-name>reader</role-name></security-role>
</web-app>""")
    run('jar', 'cf', 'probe.war', '-C', 'web', '.')
    run(cli, 'wasm', '--java-version', '25', *sys.argv[1:], 'probe.war', '-o', 'probe.wasm')
    entries = []
    for name in ['server', 'ca', 'outsider', 'alice', 'guest', 'other', 'expired']:
        own = name in ['server', 'ca', 'outsider']
        run('openssl', 'req', '-new', '-newkey', 'ec', '-pkeyopt', 'ec_paramgen_curve:prime256v1',
            '-nodes', '-subj', '/CN='+name, '-keyout', name+'.key',
            *(['-x509', '-days', '1', '-addext', 'subjectAltName=IP:127.0.0.1'] if own else []),
            '-out', name+('.pem' if own else '.csr'))
        if not own:
            run('openssl', 'x509', '-req', '-in', name+'.csr', '-CA', 'ca.pem', '-CAkey', 'ca.key',
                '-CAcreateserial', '-days', '-1' if name == 'expired' else '1', '-out', name+'.pem')
        if name in ['alice', 'guest']:
            der = ssl.PEM_cert_to_DER_cert((p/(name+'.pem')).read_text())
            entries.append(dict(name='user'+name, sha256=hashlib.sha256(der).hexdigest(),
                                roles=['reader'] if name == 'alice' else []))
    (p/'realm.json').write_text(json.dumps(dict(certificates=entries)))
    command = [cli, 'run', '--listen', '127.0.0.1:0', '--allow-dir', '',
               '--tls-cert', 'server.pem', '--tls-key', 'server.key']
    ca = ['--tls-client-ca', 'ca.pem']
    realm = ['--realm', 'realm.json']
    if not legacy and len(sys.argv) == 1:
        duplicate = dict(certificates=[entries[0], entries[0]])
        (p/'duplicate.json').write_text(json.dumps(duplicate))
        for flags, message in [
            (realm, 'CLIENT-CERT and --tls-client-ca'),
            (ca, 'CLIENT-CERT requires --realm'),
            (ca + ['--realm', 'duplicate.json'], 'duplicate client certificate fingerprint')
        ]:
            failure = subprocess.run(command + flags + ['probe.wasm'], cwd=p,
                                     capture_output=True, text=True, timeout=45)
            assert failure.returncode and message in failure.stderr, failure.stderr
    if legacy:
        (p/'unjw.config.json').write_text(json.dumps(dict(run=ca)))
        ca = ['--config', 'unjw.config.json']
    log = p/'server.log'
    with log.open('w') as out:
        proc = subprocess.Popen(command + ca + realm + ['probe.wasm'], cwd=p,
                                stdout=out, stderr=out)
        try:
            for _ in range(1800):
                match = re.search(r'https://127\.0\.0\.1:(\d+)/', log.read_text())
                if match or proc.poll() is not None:
                    break
                time.sleep(.2)
            assert match, log.read_text()
            port = int(match[1])
            public = request(None, '/public')
            assert public == (200, 'null/null/-/false/-'), public
            for who in [None, 'guest', 'other']:
                result = request(who, '/private')
                assert result[0] == 403, (who, result)
            result = request('alice', '/private')
            assert result == (200, 'CLIENT_CERT/useralice/useralice/true/CN=alice'), result
            assert request(None, '/private')[0] == 403
            for invalid in ['outsider', 'expired']:
                try:
                    request(invalid, '/public')
                except (ssl.SSLError, ConnectionResetError, http.client.RemoteDisconnected):
                    pass
                else:
                    raise AssertionError(invalid + ' certificate accepted')
            if b'HTTP2' in subprocess.check_output(['curl', '--version']):
                url = f'https://127.0.0.1:{port}/private'
                text = subprocess.check_output([
                    'curl', '-q', '--noproxy', '*', '--max-time', '20', '--http2', '-fsS',
                    '--cert', 'alice.pem', '--key', 'alice.key', '--cacert', 'server.pem',
                    '-w', '/%{http_version}/%{num_connects}\n', url, url
                ], cwd=p, text=True)
                assert text.splitlines() == [result[1]+'/2/1', result[1]+'/2/0'], text
            print('PASS Servlet CLIENT-CERT')
        except Exception:
            print(log.read_text(), file=sys.stderr)
            raise
        finally:
            proc.terminate()
            proc.wait(timeout=30)
