#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
for variant in independent session synchronized; do
    source=tests/fixtures/IndependentServlet.java
    if [[ $variant == session ]]; then
        sed '/int scale = Integer/i\        request.getSession();' "$source" > "$work/IndependentServlet.java"
        source="$work/IndependentServlet.java"
    elif [[ $variant == synchronized ]]; then
        sed 's/protected void doGet/protected synchronized void doGet/' "$source" > "$work/IndependentServlet.java"
        source="$work/IndependentServlet.java"
    fi
    javac --release 17 -cp "$tomcat" -d "$work/war/WEB-INF/classes" "$source"
    jar cf "$work/$variant.war" -C "$work/war" .
    UNJW_TRACE_OPTIMIZATIONS=1 "$cli" compile --java-version 25 "$work/$variant.war" -o "$work/$variant.wasm"
    grep -aq 'unjw-servlet-compute' "$work/$variant.wasm"
done
grep -aq 'unjw-servlet-slots-v1' "$work/independent.wasm"
if grep -aq 'unjw-servlet-slots-v1' "$work/session.wasm" "$work/synchronized.wasm"; then
    echo 'session access or synchronized handler admitted' >&2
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
                                   "127.0.0.1:0", root / "independent.wasm"], stdout=log, stderr=log)
        try:
            deadline = time.monotonic() + 90
            while server.poll() is None and time.monotonic() < deadline:
                match = re.search(r"Serving HTTP on http://127.0.0.1:(\d+)", path.read_text())
                if match:
                    break
                time.sleep(.1)
            else:
                raise RuntimeError(path.read_text())

            def check(scale):
                conn = http.client.HTTPConnection("127.0.0.1", int(match[1]), timeout=30)
                try:
                    # XOR permutes this power-of-two range for any mask in it.
                    conn.request("GET", f"/total?scale={scale}&mask={scale * 7}")
                    response = conn.getresponse()
                    n = 1 << (24 if scale & 1 else 22)
                    expected = (scale * (1 + n * (n-1)//2) + 2**31) % 2**32 - 2**31
                    if scale == 0:
                        # Both increments run entirely on the owner. No suspension
                        # inside either ++, despite suspension between the two.
                        expected = 97 * 1000 + 97
                    data = response.read().decode()
                    assert (response.status, data) == (200, str(expected)), (scale, response.status, data)
                finally:
                    conn.close()

            check(1)
            with ThreadPoolExecutor(max_workers=16) as clients:
                list(clients.map(check, range(2, 98)))
            check(0)
        finally:
            server.terminate()
            server.wait(timeout=15)
    trace = path.read_text()
    parked = re.findall(r"compute=park token=(\d+)", trace)
    resumed = re.findall(r"compute=resume token=(\d+)", trace)
    assert sorted(parked) == sorted(resumed) and len(set(parked)) == len(parked)
    peak = max(map(int, re.findall(r"servlet suspended=(\d+)", trace)), default=0)
    print(f"cap={cap} peak={peak} completed={len(resumed)} reordered={parked != resumed}")
    assert peak <= min(3,cap-1)
    if cap == 4 and "after_cgroup=4" in trace:
        assert peak == 3, trace[-1500:]
PY
