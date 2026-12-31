#!/usr/bin/env bash
# Compare registration only. Never send a signal to the test processes.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) != Linux || $(uname -m) != x86_64 ]]; then echo "SKIP Linux x86_64 signal numbers"; exit 0; fi
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/classes"
javac -source 8 -target 8 -Xlint:-options -d "$work/classes" tests/fixtures/HostSignalProbe.java \
    2>"$work/javac.log" || { cat "$work/javac.log" >&2; exit 1; }
jar cfe "$work/app.jar" HostSignalProbe -C "$work/classes" .
"$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
if [[ $release == 25 ]]; then
    grep -aFq 'unjw:runtime/signals' "$work/app.wasm"
    "$cli" wasm --web --java-version 25 "$work/app.jar" -o "$work/browser.wasm"
    if grep -aFq 'unjw:runtime/signals' "$work/browser.wasm"; then
        echo "Browser application imports process signals" >&2
        exit 1
    fi
    echo "PASS browser signal isolation"
fi
"$java" -XX:-UsePerfData -jar "$work/app.jar" > "$work/reference"
"$cli" run "$work/app.wasm" > "$work/actual"
# Linux JDK 8 reserves USR1. The guest accepts it on every target
# following the newer JDKs. Check both outcomes explicitly.
if [[ $release == 8 ]]; then
    sed -i 's/^reserved USR1 Signal already used by VM or OS: SIGUSR1$/accepted USR1 10/' "$work/reference"
fi
diff -u "$work/reference" "$work/actual"
echo "PASS signal registration (Java $release)"
# The delivery reference must accept both USR1 and USR2.
if [[ $release == 8 ]]; then java=${UNJW_SIGNAL_REFERENCE_JAVA:-java}; fi
python3 - "$java" "$cli" "$work" <<'PYTHON'
import difflib
import select
import signal
import subprocess
import sys
import time

java, cli, work = sys.argv[1:]
signals = {"ready USR1": signal.SIGUSR1, "ready USR2": signal.SIGUSR2}

def run(command):
    output = []
    deadline = time.monotonic() + 45
    with subprocess.Popen(command, stdout=subprocess.PIPE, bufsize=0) as proc:
        try:
            while True:
                if not select.select([proc.stdout], [], [], max(0, deadline-time.monotonic()))[0]:
                    raise TimeoutError((command, output))
                line = proc.stdout.readline()
                if not line:
                    break
                text = line.decode().strip()
                output.append(text)
                if text in signals:
                    with open(f"/proc/{proc.pid}/status") as status:
                        caught = int(next(row.split()[1] for row in status if row.startswith("SigCgt:")), 16)
                    if not caught & (1 << (signals[text] - 1)):
                        raise AssertionError(f"no OS handler: {text}")
                    if command[0] == cli:
                        # The other user signal has either not been registered
                        # yet or has already been restored by the guest.
                        other = signal.SIGUSR1 if signals[text] == signal.SIGUSR2 else signal.SIGUSR2
                        if caught & (1 << (other - 1)):
                            raise AssertionError(f"unexpected OS handler: {other.name}")
                    proc.send_signal(signals[text])
            if proc.wait(timeout=5) != 0:
                raise RuntimeError((command, output))
        finally:
            if proc.poll() is None:
                proc.kill()
    if [s for s in output if s in signals] != ["ready USR1"]*2 + ["ready USR2"]*2:
        raise AssertionError(output)
    return output

expected = run([java, "-XX:-UsePerfData", "-jar", work+"/app.jar", "delivery"])
actual = run([cli, "run", work+"/app.wasm", "--", "delivery"])
if actual != expected:
    sys.exit("\n".join(difflib.unified_diff(expected, actual, "OpenJDK", "unjw", lineterm="")))
PYTHON
echo "PASS signal delivery (Java $release)"
