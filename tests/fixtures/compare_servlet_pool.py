"""A fixed pool created by a listener survives initialization and serves requests."""
import http.client
import os
import re
import subprocess
import sys
import tempfile
import time


def exercise(command, log):
    reference = command[0] == "java"
    process = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT,
                               stdin=subprocess.PIPE if reference else None)

    def output():
        return os.pread(log.fileno(), os.fstat(log.fileno()).st_size, 0)

    def wait_for(pattern, seconds):
        deadline = time.monotonic() + seconds
        while process.poll() is None and time.monotonic() < deadline:
            match = re.search(pattern, output())
            if match:
                return match
            time.sleep(0.05)
        raise AssertionError(f"missing {pattern!r}, exit={process.poll()}")

    try:
        port = int(wait_for(rb"Serving HTTP on http://127\.0\.0\.1:(\d+)/", 180)[1])
        # Require progress before the first request can drive a guest callback.
        wait_for(b"pool-probe idle", 30)
        for expected in (b"1/2", b"1/3"):
            client = http.client.HTTPConnection("127.0.0.1", port, timeout=30)
            try:
                client.request("GET", "/tasks")
                response = client.getresponse()
                result = (response.status, response.read())
                if result != (200, expected):
                    raise AssertionError(result)
            finally:
                client.close()
    finally:
        if process.poll() is None:
            if reference:
                process.stdin.close()
            else:
                process.terminate()
        try:
            process.wait(timeout=30)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
            raise
    events = re.findall(rb"pool-probe (\w+)", output())
    if events != [b"started", b"idle", b"stopped"] or process.returncode:
        raise AssertionError((events, process.returncode))
    print(f"PASS {command[0]} Servlet pool lifecycle")


with tempfile.TemporaryFile() as log:
    try:
        exercise(sys.argv[1:], log)
    except Exception:
        log.seek(0)
        sys.stderr.write(log.read().decode(errors="replace")[-3500:])
        raise
