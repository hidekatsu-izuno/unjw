#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
for variant in local eager shared connection; do
    source=tests/fixtures/LocalWorkServlet.java
    if [[ $variant == eager ]]; then
        sed 's/@WebServlet("\/local")/@WebServlet(value="\/local", loadOnStartup=1)/' "$source" > "$work/LocalWorkServlet.java"
        source="$work/LocalWorkServlet.java"
    elif [[ $variant == shared ]]; then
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
grep -aq 'unjw-servlet-direct-v1' "$work/local.wasm"
grep -aq 'unjw-servlet-direct-v1' "$work/eager.wasm"
if grep -aq 'unjw-servlet-direct-v1' "$work/connection.wasm"; then
    echo 'unexpected direct entry for unverified handler' >&2
    exit 1
fi
if grep -aq 'unjw-servlet-isolated-v1' "$work/shared.wasm" "$work/connection.wasm"; then
    echo 'replicated shared state or connection identity' >&2
    exit 1
fi
UNJW_TRACE_COMPUTE=1 python3 - "$cli" "$work" <<'PY'
import http.client, pathlib, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
cli, root = sys.argv[1], pathlib.Path(sys.argv[2])
# Hide the optional entry to exercise the ordinary dispatch ABI too.
legacy = root / "legacy.wasm"
legacy.write_bytes((root / "local.wasm").read_bytes().replace(
    b"unjw-servlet-direct-v1", b"unjw-servlet-hidden-v1"))
reference = None
for module, cap in [("legacy.wasm", 1), ("eager.wasm", 1), ("local.wasm", 1), ("local.wasm", 2), ("local.wasm", 4)]:
    path = root / "trace"
    with path.open("w") as log:
        server = subprocess.Popen([cli, "run", "--max-cpus", str(cap), "--listen",
                                   "127.0.0.1:0", root / module], stdout=log, stderr=log)
        try:
            deadline = time.monotonic() + 90
            while server.poll() is None and time.monotonic() < deadline:
                match = re.search(r"Serving HTTP on http://127.0.0.1:(\d+)", path.read_text())
                if match:
                    break
                time.sleep(.1)
            else:
                raise RuntimeError(path.read_text())

            observed = []
            for method in ("GET", "HEAD", "OPTIONS", "POST", "UNKNOWN"):
                conn = http.client.HTTPConnection("127.0.0.1", int(match[1]), timeout=30)
                try:
                    conn.request(method, "/local?id=1", headers={"X-Request": "verb"})
                    response = conn.getresponse()
                    body = response.read()
                    # GET includes ephemeral client and server ports in its first line.
                    if method == "GET":
                        body = body.split(b"\n", 1)[1]
                    observed.append((response.status, response.getheader("Allow"), body))
                finally:
                    conn.close()
            if reference is None:
                reference = observed
            assert observed == reference, (module, observed, reference)

            def check_on(conn, n):
                conn.request("GET", f"/local?id={n}", headers={"X-Request": f"v{n}"})
                remote = conn.sock.getsockname()[1]
                local = conn.sock.getpeername()[1]
                response = conn.getresponse()
                expected = f"v{n}|/local|id={n}|{remote}|{local}|http|false|HTTP/1.1\n"
                expected += ''.join(f"{i+n},item-{(i*133*n)%32767}\n" for i in range(100))
                assert (response.status, response.read().decode()) == (200, expected), n

            def check(n):
                conn = http.client.HTTPConnection("127.0.0.1", int(match[1]), timeout=30)
                try:
                    check_on(conn, n)
                finally:
                    conn.close()

            with ThreadPoolExecutor(max_workers=16) as clients:
                list(clients.map(check, range(1, 257)))
            # More than two frames must let Hyper drain the channel before
            # the same connection processes a subsequent request.
            conn = http.client.HTTPConnection("127.0.0.1", int(match[1]), timeout=15)
            try:
                # Alternate buffered and streaming writes on one socket.
                # A completed task can be recycled, a suspended writer cannot.
                check_on(conn, 7)
                sock = conn.sock
                check_on(conn, 13)
                for headers in ({}, {"Cookie": "a=b"}, {"Authorization": "Basic YTpi"}, {}):
                    offset = path.stat().st_size
                    conn.request("GET", "/local?id=0", headers=headers)
                    response = conn.getresponse()
                    assert response.status == 200
                    assert response.read() == b"0123456789abcdef" * 8192 + b"end\n"
                    if headers:
                        assert " local=1" not in path.read_bytes()[offset:].decode(errors="replace")
                    check_on(conn, 29)
                    check_on(conn, 31)
                    assert conn.sock is sock and sock is not None
            finally:
                conn.close()
        except Exception:
            print(path.read_text()[-2000:], file=sys.stderr)
            raise
        finally:
            server.terminate()
            try:
                server.wait(timeout=15)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()
                raise
    trace = path.read_text()
    peak = max(map(int, re.findall(r"unjw isolated pending=(\d+)", trace)), default=0)
    local = trace.count(" local=1")
    retries = trace.count("unjw isolated retry=1")
    assert retries <= local
    print(f"cap={cap} peak={peak} local={local} retries={retries} responses=256")
    for source in ("caller", "owner"):
        samples = [int(n) for n in re.findall(rf"unjw load source={source} elapsed_us=(\d+)", trace)]
        if samples:
            print(f"cap={cap} load={source} count={len(samples)} mean_us={sum(samples)/len(samples):.1f}")
    assert "error calling binary Servlet" not in trace
    assert "error stopping local Servlet" not in trace
    if cap == 1:
        assert local == 0
    assert peak <= cap
    if peak == cap:
        assert f"pending={cap} local=1 lent=true" in trace
    assert all(int(n) < cap for n in re.findall(r"pending=(\d+) local=1 lent=false", trace))
    if cap > 1 and re.search(r"after_cgroup=[2-9]", trace):
        assert peak > 0 and local > 0, trace[:1200]
PY
