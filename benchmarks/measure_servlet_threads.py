"""Linux/JDK 25. Attribute server CPU by thread, then trace phases separately."""
from bisect import bisect_right
from collections import defaultdict
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import tempfile
import argparse
import time

import run_servlet_bench as bench


PATHS = ("/ping", "/json?n=20", "/compute?n=50000")
TOTAL = 9600


def snapshot(pid):
    threads = {}
    for entry in Path(f"/proc/{pid}/task").iterdir():
        try:
            runtime, ready, _ = map(int, (entry / "schedstat").read_text().split())
            stat = (entry / "stat").read_text().rsplit(")", 1)[1].split()
            threads[(int(entry.name), stat[19])] = (runtime, ready, (entry / "comm").read_text().strip())
        except (FileNotFoundError, ProcessLookupError):
            continue
    return threads


def roles(pid, java, log):
    if java:
        dump = subprocess.check_output(["jcmd", str(pid), "Thread.print"], text=True)
        result = {}
        for name, tid in re.findall(r'^"([^"]+)".*? nid=(0x[0-9a-f]+|\d+)\b', dump, re.M):
            if name.startswith("http-"):
                role = "exec" if "-exec-" in name else "poller" if "Poller" in name else "accept"
            else:
                role = "main" if name == "main" else "other"
            result[int(tid, 0)] = role
        assert "exec" in result.values(), dump[:400]
        return result
    result = {int(t): r for r, t in re.findall(r"role=(\w+) tid=(\d+)", log.read_text())}
    assert "owner" in result.values() and "io" in result.values(), log.read_text()[:400]
    result[pid] = "main"
    return result


def measure(pid, port, path, clients, names):
    before = snapshot(pid)
    start = time.monotonic_ns()
    row = bench.run_http_bench(port, path, clients, TOTAL // clients)
    elapsed = time.monotonic_ns() - start
    after = snapshot(pid)
    assert row["ok"] == TOTAL and not row["err"]
    groups = defaultdict(list)
    for key in before.keys() & after.keys():
        cpu, ready, comm = after[key]
        role = names.get(key[0], "compute" if comm.startswith("unjw-compute") else "other")
        groups[role].append([(cpu - before[key][0]) / elapsed, (ready - before[key][1]) / elapsed])
    row.update(groups=groups, elapsed_ns=elapsed, unmatched=len(before.keys() ^ after.keys()))
    return row


def concurrency(rows):
    """Elapsed overlap from request setup to reply handoff, including preemption."""
    drivers = defaultdict(list)
    executing = defaultdict(list)
    events = defaultdict(int)
    local_starts, local_ends = [], []
    queued = []
    for row in rows:
        queue, setup, guest, finish, _, _, _, local, driver, start = row[:10]
        end = start + setup + guest + finish
        if local:
            executing[row[15]].append(end - start)
            local_starts.append(start)
            local_ends.append(end)
        else:
            queued.append(start - queue)
        events[start] += 1
        events[end] -= 1
        drivers[driver].append((local, queue, start, end))
    elapsed = defaultdict(int)
    active = 0
    previous = min(events)
    for when, delta in sorted(events.items()):
        elapsed[active] += when - previous
        active += delta
        assert active >= 0
        previous = when
    duration = sum(elapsed.values())
    assert active == 0 and duration > 0
    assert sum(k * ns for k, ns in elapsed.items()) == sum(sum(r[1:4]) for r in rows)
    # Approximate local occupancy when a request was marked for dispatch.
    # Pool admission occurs later and may see a different set of loans.
    local_starts.sort()
    local_ends.sort()
    owner_at_depth = defaultdict(int)
    for when in queued:
        depth = bisect_right(local_starts, when) - bisect_right(local_ends, when)
        owner_at_depth[depth] += 1
    by_driver = {}
    for driver, group in sorted(drivers.items()):
        by_driver[driver] = dict(
            requests=len(group),
            local=sum(local for local, *_ in group),
            queue_us=statistics.mean(r[1] for r in group) / 1000,
            local_fraction=sum(end - start for local, _, start, end in group if local) / duration,
            last_finish_us=(max(r[3] for r in group) - min(events)) / 1000,
        )
    workers = {tid: dict(requests=len(intervals), fraction=sum(intervals) / duration)
               for tid, intervals in executing.items()}
    assert sum(v["requests"] for v in workers.values()) == len(local_starts)
    return dict(drivers=by_driver, executing_drivers=workers, elapsed_ns=duration, owner_at_depth=owner_at_depth,
                concurrency_fraction={n: ns / duration for n, ns in elapsed.items() if ns})


def slow_replies(rows):
    """Break down the slowest 1% from admission to buffered reply receipt."""
    # Columns 11 and 12 come from the same request as the dispatch trace.
    # finish can overlap receipt, so use dispatch-to-send instead of finish.
    assert all(len(r) in (16, 18, 19) and min(r[11:]) >= 0 for r in rows)
    slow = sorted(rows, key=lambda r: r[0] + r[11] + r[12])[-max(1, len(rows) // 100):]
    def mean_us(values):
        return statistics.mean(values) / 1000
    return dict(count=len(slow), owner=sum(not r[7] for r in slow),
                claimed=sum(r[10] >= 0 for r in slow),
                queue_us=mean_us(r[0] for r in slow),
                execution_us=mean_us(r[11] for r in slow),
                delivery_us=mean_us(r[12] for r in slow),
                total_us=mean_us(r[0] + r[11] + r[12] for r in slow))


def slow_roundtrips(rows, client):
    """Follow the slowest client requests through both processes on loopback."""
    # Each worker uses a single TCP connection and waits for the entire
    # response before sending another request. Match by port and time,
    # independent of the order in which handlers returned to the server.
    ordered = sorted(rows, key=lambda r: (r[13], r[14]))
    trips = []
    for r, (port, start, end, first, delay) in zip(ordered, sorted(client), strict=True):
        assert port == r[13] and port > 0
        before = r[14] - start
        after = end - (r[14] + r[0] + r[11] + r[12])
        assert before >= 0 and after >= 0, (port, before, after)
        trips.append((end - start, before, r[0], r[11], r[12], after, r[7]))
    slow = sorted(trips, key=lambda t: t[0])[-max(1, len(trips) // 100):]
    keys = ("total_us", "before_us", "queue_us", "execution_us", "delivery_us", "after_us")
    return dict(count=len(slow), owner=sum(not row[-1] for row in slow),
                **{k: statistics.mean(row[i] for row in slow) / 1000
                   for i, k in enumerate(keys)})


def single_connection(rows, client, unjw):
    """Compare the same client-observed tail across Servlet implementations."""
    # No pipelining or reconnects. Even if the runtime reuses a task, the
    # next Servlet entry cannot precede the next request on this socket.
    def entry(row):
        return row[14] + row[0] + row[1] if unjw else row[7]

    traced = unjw and len(rows[0]) in (18, 19)
    trips = []
    for r, (_, start, end, first, delay) in zip(sorted(rows, key=entry), sorted(client), strict=True):
        assert start <= first <= end
        enter = entry(r)
        assert start <= enter <= end, (start, enter, end)
        # A response may reach the client before the handler returns.
        leave = min(enter + r[2], end)
        trips.append((end - start, enter - start, leave - enter, end - leave,
                      r[5], enter + r[2] > end, first, end, delay, *r[16:]))
        if traced:
            assert len(r) == len(rows[0]) and 0 <= r[17] <= r[5], r
            if len(r) == 19:
                assert 0 <= r[18] <= r[17], r
    trips.sort()
    keys = ("total_us", "before_guest_us", "guest_us", "after_guest_us", "guest_cpu_us")
    def summarize(group):
        delays = [t[8] for t in group if t[8] >= 0]
        extra = dict(stamped=len(delays),
                     receive_delay_us=statistics.mean(delays) / 1000 if delays else None,
                     read_rest_us=statistics.mean(t[7] - t[6] for t in group) / 1000)
        if traced:
            extra.update(import_calls=statistics.mean(t[9] for t in group),
                         import_cpu_us=statistics.mean(t[10] for t in group) / 1000,
                         other_cpu_us=statistics.mean(t[4] - t[10] for t in group) / 1000)
            if len(rows[0]) == 19:
                extra["write_cpu_us"] = statistics.mean(t[11] for t in group) / 1000
        return dict(count=len(group), overlap=sum(t[5] for t in group), **extra,
                    **{key: statistics.mean(t[i] for t in group) / 1000
                       for i, key in enumerate(keys)})
    # Equal-sized groups around p99 and in the upper tail (20 of 2,000).
    n = max(1, len(trips) // 100)
    middle = len(trips) - n
    return dict(all=summarize(trips), slow=summarize(trips[-n:]),
                near_p99=summarize(trips[middle - n // 2:middle + n - n // 2]),
                worst=summarize(trips[-1:]))


def trace(log, proc, port, name, runs):
    # Both processes buffer samples and dump them on graceful shutdown.
    # Drain all prior responses before moving to a different path.
    # Rotate sizes between rounds so no size is always measured first.
    for i, clients in enumerate((1, 1, 1) if args.json_sizes else (4, 16, 1)):
        paths = PATHS[i:] + PATHS[:i] if args.json_sizes else PATHS
        for path in paths:
            time.sleep(.15)
            row = bench.run_http_bench(port, path, clients, 2000 // clients,
                                       trace_client=clients == 1 or name == "unjw_trace")
            assert row["ok"] == 2000 and not row["err"]
            runs.append(dict(path=path, c=clients, body_bytes=row["bytes"]))
            if clients == 1 or name == "unjw_trace":
                assert row["reconn"] == 0 and len({x[0] for x in row["client"]}) == clients
                runs[-1]["client"] = row["client"]
    time.sleep(.15)
    bench.stop_server(proc)
    prefix = name.split("_")[0].encode() + b" phases "
    with log.open("rb") as f:
        samples = [list(map(int, line.split()[2:])) for line in f if line.startswith(prefix)]
    # readiness, 3 body checks + warmups, and the measured groups
    start = 1 + len(PATHS) * (1 + 12000)
    assert len(samples) == start + len(runs) * 2000, (len(samples), proc.poll())
    keys = ("queue", "setup", "guest", "finish", "setup_cpu", "guest_cpu", "finish_cpu")
    replies = []
    if name == "unjw_trace":
        with log.open("rb") as f:
            replies = [list(map(int, line.split()[2:])) for line in f if line.startswith(b"unjw reply ")]
        # Every WAR route here returns one buffered response. The two streams
        # can reorder within a group, so never join them by request position.
        assert len(replies) == len(samples), (len(replies), len(samples))
    for run in runs:
        if replies:
            reply_rows = replies[start:start + 2000]
            # Time from send return until receive can be negative when I/O
            # runs concurrently. Only count the non-overlapping tail.
            fields = ("send_wall", "send_cpu", "receive", "after_send")
            columns = zip(*[(wall, cpu, end, max(0, end - wall)) for wall, cpu, end in reply_rows])
            run["reply"] = {key: [statistics.median(col) / 1000, sorted(col)[1979] / 1000,
                                   statistics.mean(col) / 1000] for key, col in zip(fields, columns)}
            run["overlap"] = sum(end < wall for wall, cpu, end in reply_rows)
            print("reply", run["c"], run["path"], run["overlap"], run["reply"], flush=True)
        rows = samples[start:start + 2000]
        start += 2000
        if run["c"] == 1:
            run["single"] = single_connection(rows, run["client"], name == "unjw_trace")
            if name == "tomcat_trace":
                del run["client"]
            print("single", name, run["path"], run["single"], flush=True)
        if name == "unjw_trace":
            assert all(row[7] in (0, 1) for row in rows)
            run["slow_replies"] = slow_replies(rows)
            run["slow_roundtrips"] = slow_roundtrips(rows, run.pop("client"))
            print("slow_roundtrips", run["c"], run["path"], run["slow_roundtrips"], flush=True)
            assert sorted(row[12] for row in rows) == sorted(r[2] for r in reply_rows)
            print("slow_replies", run["c"], run["path"], run["slow_replies"], flush=True)
            claims = [row for row in rows if row[10] >= 0]
            assert all(row[7] and row[10] <= row[0] for row in claims)
            run["claimed"] = len(claims)
            run["transferred"] = sum(r[7] and r[8] != r[15] and r[10] < 0 for r in rows)
            if claims:
                run["claim_wait_us"] = {
                    "before": statistics.mean(row[0] - row[10] for row in claims) / 1000,
                    "after": statistics.mean(row[10] for row in claims) / 1000,
                }
            run.update(concurrency(rows))
            print("concurrency", run["c"], run["path"],
                  run["concurrency_fraction"], flush=True)
            run["local"] = sum(row[7] for row in rows)
            run["executor_cpu"] = {}
            for flag, key in ((0, "owner_queue"), (1, "local_queue")):
                group = [row for row in rows if row[7] == flag]
                delays = sorted(row[0] for row in group)
                if delays:
                    run["executor_cpu"]["local" if flag else "owner"] = {
                        keys[i]: statistics.mean(row[i] for row in group) / 1000
                        for i in range(4, 7)
                    }
                    run[key] = [statistics.median(delays) / 1000,
                                delays[(99 * len(delays) - 1) // 100] / 1000,
                                statistics.mean(delays) / 1000]
        reused = sum(row[0] == -1 for row in rows)
        for row in rows:
            if row[0] == -1:
                row[0] = 0
        phases = {key: [statistics.median(col) / 1000, sorted(col)[1979] / 1000,
                        statistics.mean(col) / 1000] for key, col in zip(keys, zip(*rows))}
        run.update(phases=phases, same_task=reused)
        print(name, run["c"], run["path"], reused, [round(v[0], 2) for v in phases.values()], flush=True)


def summarize(runs):
    for clients in (4, 16):
        for path in PATHS:
            rows = [r for r in runs if r["c"] == clients and r["path"] == path]
            groups = sorted(set().union(*(r["groups"] for r in rows)))
            stats = {}
            for group in groups:
                samples = [r["groups"].get(group, []) for r in rows]
                stats[group] = tuple(round(statistics.median(
                    sum(thread[k] for thread in sample) for sample in samples
                ), 3) for k in (0, 1))
            print(clients, path, round(statistics.median(r["rps"] for r in rows)),
                  "CPU/ready", stats, flush=True)


def run(command, unused_port):
    work = bench.WORK
    hooks = work / "hooks"
    subprocess.run(["javac", "-d", hooks, bench.BENCH_DIR / "TomcatPhases.java"], check=True)
    subprocess.run(["java", "-cp", f"{hooks}:{bench.TOMCAT_JAR}", "TomcatPhases", hooks], check=True)
    cp = f"{work / 'server'}:{bench.TOMCAT_JAR}:{bench.ANNOTATIONS_JAR}"
    expected = {}
    report = bench.RESULTS / args.result_name
    results = json.loads(report.read_text()) if args.trace_only and not args.json_sizes and report.exists() else {}
    allowed = sorted(os.sched_getaffinity(0))
    assert len(allowed) == 4, allowed
    for mode in (("trace",) if args.trace_only else ("normal", "three", "trace")):
        for java in (True, False):
            name = ("tomcat" if java else "unjw") + "_" + mode
            log = work / (name + ".log")
            port = bench.free_port()
            env = dict(os.environ, UNJW_TRACE_SERVLET_THREADS="1")
            if java:
                base = work / name
                (base / "webapps").mkdir(parents=True)
                classes = f"{hooks}:{cp}" if mode == "trace" else cp
                cmd = ["java", "-cp", classes, "BenchTomcatServer", base, work / "bench.war", str(port)]
            else:
                cmd = [str(arg).replace(f":{unused_port}", f":{port}") for arg in command]
                if mode == "trace":
                    env["UNJW_TRACE_SERVLET_PHASES"] = "1"
            if mode == "three":
                cmd = ["taskset", "-c", ",".join(map(str, allowed[:3])), *cmd]
            with log.open("wb") as stream:
                proc = subprocess.Popen(cmd, env=env, stdout=stream, stderr=stream)
                try:
                    bench.wait_for_server_ready(proc, port)
                    cpus = sorted(os.sched_getaffinity(proc.pid))
                    for path in PATHS:
                        status, _, body = bench.fetch_body(port, path)
                        assert status == 200 and expected.setdefault(path, body) == body
                        warm = bench.run_http_bench(port, path, 16, 750)
                        assert warm["ok"] == 12000 and not warm["err"]
                    runs = []
                    results[name] = dict(cpus=cpus, runs=runs)
                    if mode == "trace":
                        trace(log, proc, port, name, runs)
                    else:
                        names = roles(proc.pid, java, log)
                        for clients in (4, 16, 16, 4, 4, 16):
                            for path in PATHS:
                                runs.append(measure(proc.pid, port, path, clients, names))
                        print(name, cpus, "unmatched", sum(row["unmatched"] for row in runs), flush=True)
                        summarize(runs)
                except Exception:
                    print(log.read_bytes()[-1600:])
                    raise
                finally:
                    bench.stop_server(proc)
            report.write_text(json.dumps(results, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--trace-only", action="store_true")
    parser.add_argument("--json-sizes", action="store_true",
                        help="trace one connection with three buffered JSON body sizes")
    parser.add_argument("--result-name")
    args = parser.parse_args()
    if args.json_sizes:
        PATHS = tuple(f"/json?n={n}" for n in (1, 20, 100))
        args.trace_only = True
        args.result_name = args.result_name or "servlet_json_sizes.json"
    args.result_name = args.result_name or "servlet_threads.json"
    if Path(args.result_name).name != args.result_name or not args.result_name.endswith(".json"):
        parser.error("expected a JSON filename in target/benchmarks")
    with tempfile.TemporaryDirectory() as directory:
        bench.WORK = Path(directory)
        bench.HTTP_BENCH = bench.WORK / "http_bench"
        subprocess.run(["gcc", "-O2", "-pthread", bench.BENCH_DIR / "http_bench.c",
                        "-o", bench.HTTP_BENCH], check=True)
        bench.main(diagnostic=run)
