#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=PreferencesStorageProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/probe.jar" "$probe" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    root=$(mktemp -d "$work/root-XXXXXX")
    mkdir -p "$root"/{jdk,mixed,inverse}/.systemPrefs
    "$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
    for op in write update read delete removed; do
        "$java" -jar "$work/probe.jar" "$root/jdk" "$op" >"$work/expected"
        # Alternate writers and readers on a single mount. This also checks
        # orderly shutdown, since the last put follows the explicit flush.
        case $op in
            update|removed) "$java" -jar "$work/probe.jar" "$root/mixed" "$op" >"$work/actual" ;;
            *) "$cli" run --allow-dir "$root/mixed::/prefs" "$work/probe.wasm" -- /prefs "$op" >"$work/actual" ;;
        esac
        diff -u "$work/expected" "$work/actual"
        case $op in
            update|removed) "$cli" run --allow-dir "$root/inverse::/prefs" "$work/probe.wasm" -- /prefs "$op" >"$work/actual" ;;
            *) "$java" -jar "$work/probe.jar" "$root/inverse" "$op" >"$work/actual" ;;
        esac
        diff -u "$work/expected" "$work/actual"
    done
    mkdir "$root/defaults"
    "$cli" run --allow-dir "$root/defaults::/" "$work/probe.wasm" -- / defaults
    grep -q 'key="user" value="default"' "$root/defaults/.java/.userPrefs/prefs.xml"
    grep -q 'key="system" value="default"' "$root/defaults/.systemPrefs/prefs.xml"
    mkdir "$root/home"
    "$cli" run --allow-dir "$root/home::/home" "$work/probe.wasm" -- /home home
    grep -q 'key="home" value="value"' "$root/home/.java/.userPrefs/prefs.xml"
    "$cli" run "$work/probe.wasm" -- /unmounted denied >"$work/actual"
    grep -qx retained "$work/actual"
    if [[ $(uname) == Linux && $release == 25 ]]; then
        # A POSIX lock held by another process must prevent a partial commit.
        python3 - "$root/home/.java/.userPrefs" "$cli" "$root/home" "$work/probe.wasm" <<'PYLOCK'
import fcntl
import pathlib
import subprocess
import sys

directory, cli, mount, wasm = sys.argv[1:]
with (pathlib.Path(directory) / ".user.lock.guest").open("w") as lock:
    fcntl.lockf(lock, fcntl.LOCK_EX)
    result = subprocess.check_output([cli, "run", "--allow-dir", mount + "::/home",
                                      "-Duser.name=guest", wasm, "--", "/home", "denied"])
    assert result.strip() == b"retained", result
    assert b"pending" not in (pathlib.Path(directory) / "prefs.xml").read_bytes()
PYLOCK
    fi
    python3 - "$java" "$cli" "$root" "$work" <<'PYTIMER'
import pathlib
import subprocess
import sys
import time

java, cli, root, work = sys.argv[1:]
for name in ["jdk", "guest"]:
    base = pathlib.Path(root) / ("periodic-" + name)
    system = base / ".systemPrefs"
    system.mkdir(parents=True)
    files = [base / ".java/.userPrefs/timer/prefs.xml", system / "timer/prefs.xml"]
    cmd = ([java, "-jar", work + "/probe.jar", str(base)] if name == "jdk" else
           [cli, "run", "--allow-dir", str(base) + "::/prefs", work + "/probe.wasm", "--", "/prefs"])
    with subprocess.Popen(cmd + ["periodic"], stdout=subprocess.PIPE, text=True) as proc:
        for _ in range(300):
            if proc.poll() is not None:
                raise AssertionError("ended before periodic sync")
            if all(f.exists() and b'first' in f.read_bytes() for f in files):
                break
            time.sleep(0.1)
        else:
            raise AssertionError("missing periodic write")
        for f in files:
            tmp = f.with_suffix(".external")
            tmp.write_bytes(f.read_bytes().replace(b'"local"', b'"outside"').replace(b'"first"', b'"remote"'))
            tmp.replace(f)
        (base / "updated").touch()
        result, _ = proc.communicate(timeout=20)
        assert proc.returncode == 0 and result.splitlines() == [
            "[local, outside]", "second/remote", "remote"], (name, result)
PYTIMER
    echo "PASS $probe (Java $release)"
done
