#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
for variant in local shared connection; do
    source=tests/fixtures/LocalWorkServlet.java
    if [[ $variant == shared ]]; then
        sed '/extends HttpServlet {/a\    private static int requests;
             /int id = Integer/i\        requests++;' "$source" > "$work/LocalWorkServlet.java"
        source="$work/LocalWorkServlet.java"
    elif [[ $variant == connection ]]; then
        sed '/int id = Integer/i\        request.getServletConnection();' "$source" > "$work/LocalWorkServlet.java"
        source="$work/LocalWorkServlet.java"
    fi
    javac --release 17 -cp "$tomcat" -d "$work/war/WEB-INF/classes" "$source"
    jar cf "$work/$variant.war" -C "$work/war" .
    UNJW_TRACE_OPTIMIZATIONS=1 "$cli" compile --java-version 25 "$work/$variant.war" -o "$work/$variant.wasm"
done
grep -aq 'unjw-servlet-isolated-v1' "$work/local.wasm"
if grep -aq 'unjw-servlet-isolated-v1' "$work/shared.wasm" "$work/connection.wasm"; then
    echo 'replicated shared state or connection identity' >&2
    exit 1
fi
UNJW_TRACE_COMPUTE=1 python3 - "$cli" "$work" <<'PY'
import http.client, pathlib, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
cli, root = sys.argv[1], pathlib.Path(sys.argv[2])
for cap in (1, 2, 4):
    path = root / "trace"
    with path.open("w") as log:
        server = subprocess.Popen([cli, "run", "--max-cpus", str(cap), "--listen",
                                   "127.0.0.1:0", root / "local.wasm"], stdout=log, stderr=log)
        try:
            deadline = time.monotonic() + 90
            while server.poll() is None and time.monotonic() < deadline:
                match = re.search(r"Serving HTTP on http://127.0.0.1:(\d+)", path.read_text())
                if match:
                    break
                time.sleep(.1)
            else:
                raise RuntimeError(path.read_text())

            def check(n):
                conn = http.client.HTTPConnection("127.0.0.1", int(match[1]), timeout=30)
                try:
                    conn.request("GET", f"/local?id={n}", headers={"X-Request": f"v{n}"})
                    remote = conn.sock.getsockname()[1]
                    local = conn.sock.getpeername()[1]
                    response = conn.getresponse()
                    expected = f"v{n}|/local|id={n}|{remote}|{local}|http|false|HTTP/1.1\n"
                    expected += ''.join(f"{i+n},item-{(i*133*n)%32767}\n" for i in range(100))
                    assert (response.status, response.read().decode()) == (200, expected), n
                finally:
                    conn.close()

            with ThreadPoolExecutor(max_workers=16) as clients:
                list(clients.map(check, range(1, 257)))
        except Exception:
            print(path.read_text()[-2000:], file=sys.stderr)
            raise
        finally:
            server.terminate()
            server.wait(timeout=15)
    trace = path.read_text()
    peak = max(map(int, re.findall(r"unjw isolated pending=(\d+)", trace)), default=0)
    print(f"cap={cap} peak={peak} responses=256")
    assert peak < cap
    if cap > 1 and re.search(r"after_cgroup=[2-9]", trace):
        assert peak > 0, trace[:1200]
PY
