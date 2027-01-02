#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
javac --release 17 -d "$work/classes" tests/fixtures/AutoParallelProbe.java
jar cfe "$work/app.jar" AutoParallelProbe -C "$work/classes" .
"${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" >"$work/reference"
UNJW_TRACE_OPTIMIZATIONS=1 "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm" 2>"$work/compile.log" || {
    cat "$work/compile.log" >&2
    exit 1
}
cat "$work/compile.log"
# direct, transform, scaled and dynamic qualify. indexed and update must stay scalar.
[[ $(grep -cx 'unjw optimize int-map' "$work/compile.log") == 4 ]]
# sum, weighted and enhanced qualify. dependent and counted must stay scalar.
[[ $(grep -cx 'unjw optimize int-sum' "$work/compile.log") == 3 ]]
# Only dot and scaledDot use matching indices.
[[ $(grep -cx 'unjw optimize int-dot' "$work/compile.log") == 2 ]]
grep -aq 'parallel-int-dot' "$work/app.wasm"
grep -aq 'parallel-int-sum' "$work/app.wasm"
grep -aq 'parallel-int-map' "$work/app.wasm"
grep -aq 'parallel-int-array' "$work/app.wasm"
[[ $(grep -cx 'unjw optimize int-range' "$work/compile.log") == 1 ]]
grep -aq 'int-range-timed' "$work/app.wasm"
grep -aq 'compute-finish' "$work/app.wasm"
grep -aq 'parallel-matrix-timed' "$work/app.wasm"
for limit in 1 2 auto; do
    options=()
    if [[ $limit != auto ]]; then options=(--max-cpus "$limit"); fi
    UNJW_TRACE_COMPUTE=1 "$cli" run "${options[@]}" "$work/app.wasm" >"$work/result" 2>"$work/trace" || {
        cat "$work/trace" >&2
        exit 1
    }
    diff -u "$work/reference" "$work/result"
    cat "$work/trace"
    grep -q 'compute int-array lanes=' "$work/trace"
    # Two in checksum() and five in maps(). Short or invalid ranges must not dispatch.
    [[ $(grep -c '^unjw compute int-map lanes=' "$work/trace") == 7 ]]
    # One in checksum() and three in reductions().
    [[ $(grep -c '^unjw compute int-sum lanes=' "$work/trace") == 4 ]]
    [[ $(grep -c '^unjw compute int-dot lanes=' "$work/trace") == 3 ]]
    [[ $(grep -c '^unjw compute int-range lanes=' "$work/trace") == 2 ]]
    # Direct and cached products qualify. Aliases, short arrays and tiny inputs do not.
    [[ $(grep -c '^unjw compute matrix lanes=' "$work/trace") == 2 ]]
    grep -q 'compute sort lanes=' "$work/trace"
    # Each selected trial must finish exactly once, including Wasm fallback.
    awk '
        /^unjw compute (int-|matrix)/ && /reason=(parallel|feedback|wasm) / { pending[$3,$4]++ }
        /^unjw sample / { if (--pending[$3,$4] < 0 || $5 !~ /^total_us=[0-9]+$/) exit 1 }
        END { for (key in pending) if (pending[key]) exit 1 }
    ' "$work/trace"
    if [[ $limit == 1 ]]; then
        if grep -q '^unjw transfer ' "$work/trace"; then exit 1; fi
    elif grep -Eq '^unjw compute (int-array|int-map|matrix) lanes=[2-9]' "$work/trace"; then
        grep -Eq '^unjw transfer kind=out bytes=[1-9][0-9]* transfer_us=[0-9]+$' "$work/trace"
    fi
    if [[ $limit != auto ]]; then
        awk -v cap="$limit" '/^unjw compute / {split($4, a, "="); if (a[2] > cap) exit 1}' "$work/trace"
    fi
    echo "PASS auto parallel (limit $limit)"
done
if "$cli" run --max-cpus 0 "$work/app.wasm" 2>"$work/error"; then exit 1; fi
grep -q -- '--max-cpus requires a positive integer' "$work/error"

# Verify the same compiled method through a Servlet and a REST resource.
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
rest="$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar"
classes="$work/war/WEB-INF/classes"
javac --release 17 -cp "$tomcat:$rest" -d "$classes" tests/rest/Api.java tests/fixtures/AutoParallel{Probe,Servlet,Resource}.java
jar cf "$work/app.war" -C "$work/war" .
"$cli" wasm --java-version 25 "$work/app.war" -o "$work/http.wasm"
UNJW_TRACE_COMPUTE=1 python3 - "$cli" "$work" <<'PY'
import http.client, pathlib, re, subprocess, sys, threading, time
from concurrent.futures import ThreadPoolExecutor

cli, work = sys.argv[1], pathlib.Path(sys.argv[2])
expected = (work / "reference").read_text().splitlines()[0]
with (work / "server.log").open("w") as log:
    server = subprocess.Popen([cli, "run", "--max-cpus", "2", "--listen", "127.0.0.1:0",
                               work / "http.wasm"], stdout=log, stderr=log)
    try:
        deadline = time.monotonic() + 90
        while server.poll() is None and time.monotonic() < deadline:
            match = re.search(r"Serving HTTP on http://127.0.0.1:(\d+)", (work / "server.log").read_text())
            if match:
                break
            time.sleep(.1)
        else:
            raise RuntimeError((work / "server.log").read_text())
        conn = http.client.HTTPConnection("127.0.0.1", int(match[1]), timeout=30)
        headers = {}
        for path, suffix in [("/%63ompute", "/1"), ("/api/compute", ""), ("/compute;v=1", "/2")]:
            conn.request("GET", path, headers=headers)
            reply = conn.getresponse()
            data = reply.read().decode()
            assert (reply.status, data) == (200, expected + suffix), (path, reply.status, data)
            if suffix == "/1":
                headers["Cookie"] = reply.getheader("Set-Cookie").split(";")[0]
        conn.close()

        # Start independent connections together. Each session has a different
        # counter history, so switching cookies or mixing responses is visible.
        start = threading.Barrier(3, timeout=30)
        def request(path, cookie):
            client = http.client.HTTPConnection("127.0.0.1", int(match[1]), timeout=60)
            try:
                client.connect()
                start.wait()
                client.request("GET", path, headers={"Cookie": cookie} if cookie else {})
                response = client.getresponse()
                body = response.read().decode()
                assert response.status == 200, (path, response.status, body)
                return body, response.getheader("Set-Cookie")
            finally:
                client.close()

        other = None
        with ThreadPoolExecutor(max_workers=3) as clients:
            for count in (1, 2):
                first = clients.submit(request, "/compute", headers["Cookie"])
                second = clients.submit(request, "/compute", other)
                rest = clients.submit(request, "/api/compute", None)
                assert first.result()[0] == f"{expected}/{count+2}", first.result()
                body, cookie = second.result()
                assert body == f"{expected}/{count}", body
                assert rest.result()[0] == expected, rest.result()
                if other is None:
                    other = cookie.split(";")[0]
                    assert other != headers["Cookie"]
            same = [clients.submit(request, "/compute", headers["Cookie"]) for _ in range(3)]
            assert sorted(job.result()[0] for job in same) == [f"{expected}/{n}" for n in (5, 6, 7)]
    except Exception:
        print((work / "server.log").read_text()[-4000:], file=sys.stderr)
        raise
    finally:
        server.terminate()
        try:
            server.wait(timeout=10)
        except subprocess.TimeoutExpired:
            server.kill()
            server.wait()
trace = (work / "server.log").read_text()
print(trace)
assert len(re.findall(r"unjw servlet queue_us=\d+ prepare_us=\d+ admission_us=\d+", trace)) == 12
assert trace.count("compute int-array lanes=") == 12
assert trace.count("compute int-map lanes=") == 24
# A parked operation does not also take the ordinary in-request dispatch.
normal = sum(trace.count(f"compute {name} lanes=") for name in ("int-dot", "int-sum", "int-range"))
parked = re.findall(r"unjw servlet compute=park token=(\d+)", trace)
resumed = re.findall(r"unjw servlet compute=resume token=(\d+)", trace)
assert parked == resumed and len(parked) == len(set(parked)), (parked, resumed)
assert normal + len(parked) == 36
assert all(int(token) <= 9 for token in parked), "same-session queue must remain serial"
if "compute int-dot lanes=2" in trace:
    assert parked, "no synchronous handoff observed"
print("PASS Servlet and REST shared computation")
PY
