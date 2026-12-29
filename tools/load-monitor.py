"""Schedule low-load commands and record Linux guest pressure."""
import contextlib
import datetime
import fcntl
import os
from pathlib import Path
import resource
import shutil
import signal
import subprocess
import sys
import time
import zlib


def disk_reserves(root):
    # The ext4 filesystem can report hundreds of GiB free even when the
    # Windows volume backing its dynamically growing VHDX is nearly full.
    target = Path(os.environ.get("CARGO_TARGET_DIR", root / "target")).absolute()
    while not target.exists():
        target = target.parent
    yield target, 8
    if "microsoft" in os.uname().release.lower():
        drive = Path(os.environ.get("UNJW_WSL_HOST_DRIVE", "/mnt/c"))
        if not drive.is_mount():
            raise OSError(f"cannot check WSL host volume {drive}, set UNJW_WSL_HOST_DRIVE")
        yield drive, 16


def memory():
    mem = {}
    for line in Path("/proc/meminfo").read_text().splitlines():
        key, value = line.split(":", 1)
        if key in ("MemAvailable", "SwapFree", "Dirty", "Writeback"):
            mem[key] = int(value.split()[0]) // 1024
    return mem


def snapshot():
    fields = [f"{key}_MiB={value}" for key, value in memory().items()]
    for kind in ("cpu", "memory", "io"):
        path = Path("/proc/pressure") / kind
        if path.exists():
            fields.append(f"{kind}_pressure_{path.read_text().split()[1]}")
    return " ".join(fields)


def enough_headroom(mode):
    # PSI "some" is the percentage of time at least one task was stalled.
    if memory()["MemAvailable"] < (10 if mode == "build" else 6) * 1024:
        return False
    for kind, limit in (("memory", 1.0), ("io", 5.0)):
        line = (Path("/proc/pressure") / kind).read_text().splitlines()[0]
        if float(line.split()[1].split("=")[1]) >= limit:
            return False
    return True


def try_lock(fd, byte):
    try:
        fcntl.lockf(fd, fcntl.LOCK_EX | fcntl.LOCK_NB, 1, byte)
        return True
    except BlockingIOError:
        return False


def can_overlap(mode):
    try:
        return enough_headroom(mode)
    except (OSError, ValueError, IndexError, KeyError):
        # Missing pressure data permits only serial execution.
        return False


@contextlib.contextmanager
def admission(root, mode, key):
    # Keep the original checkout flock for the primary slot. The second slot,
    # test queue and output keys use byte locks on one stable inode outside
    # target (cargo clean can replace it). All locks release on process exit.
    with contextlib.ExitStack() as stack:
        primary = os.open(root, os.O_RDONLY | os.O_DIRECTORY)
        stack.callback(os.close, primary)
        state = stack.enter_context((root / ".low-load").open("a+b"))
        if mode == "legacy":
            # An older tools/low-load already acquired the checkout flock.
            fcntl.lockf(state, fcntl.LOCK_EX, 1, 1)
            yield False
            return
        if mode == "test" and key != "cli":
            # Lock any named output before joining the CLI reader queue.
            byte = 2 + zlib.crc32(os.fsencode(key))
            fcntl.lockf(state, fcntl.LOCK_EX, 1, byte)
        if mode == "build" or (mode == "test" and (key == "cli" or key.startswith("cli:"))):
            # Keep the original CLI byte for compatibility with running jobs.
            # A separate gate prevents readers overtaking a waiting rebuild.
            gate = 2 + (1 << 32)
            fcntl.lockf(state, fcntl.LOCK_EX, 1, gate)
            lock = fcntl.LOCK_EX if mode == "build" else fcntl.LOCK_SH
            fcntl.lockf(state, lock, 1, 2 + zlib.crc32(b"cli"))
            fcntl.lockf(state, fcntl.LOCK_UN, 1, gate)
        if mode == "test":
            # Waiters already queued get a turn between long suite entries.
            fcntl.lockf(state, fcntl.LOCK_EX, 1, 0)
        else:
            fcntl.flock(primary, fcntl.LOCK_EX)
        if mode == "exclusive":
            fcntl.lockf(state, fcntl.LOCK_EX, 1, 1)
            yield False
            return
        while True:
            # Serialize the pressure check and slot selection, not execution.
            fcntl.flock(state, fcntl.LOCK_EX)
            try:
                main_free = True
                if mode == "test":
                    try:
                        fcntl.flock(primary, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    except BlockingIOError:
                        main_free = False
                test_free = try_lock(state, 1)
                if (main_free and test_free) or ((main_free or test_free) and can_overlap(mode)):
                    secondary = mode == "test" and test_free
                    if secondary:
                        fcntl.flock(primary, fcntl.LOCK_UN)
                    if not secondary:
                        fcntl.lockf(state, fcntl.LOCK_UN, 1, 1)
                    break
                if mode == "test":
                    fcntl.flock(primary, fcntl.LOCK_UN)
                fcntl.lockf(state, fcntl.LOCK_UN, 1, 1)
            finally:
                fcntl.flock(state, fcntl.LOCK_UN)
            time.sleep(0.25)
        if mode == "test":
            fcntl.lockf(state, fcntl.LOCK_UN, 1, 0)
        yield secondary


def main():
    root = Path(os.environ["UNJW_LOW_LOAD_ROOT"])
    args = sys.argv[1:]
    mode, key = "legacy", "-"
    if args[0] == "--schedule":
        mode, key, args = args[1], args[2], args[3:]
    if mode == "test" and Path(command_args(args)[0]).name == "cargo":
        print("low-load: Cargo cannot run in an isolated test slot", file=sys.stderr)
        return 2
    try:
        with admission(root, mode, key) as secondary:
            return run(root, args, secondary)
    except OSError as exc:
        print(f"low-load: {exc}", file=sys.stderr)
        return 75


def command_args(args):
    # Avoid storing arbitrary arguments, paths or environment variables.
    if Path(args[0]).name == "env":
        # Recognize env NAME=value ... bash tests/example.sh without logging values.
        index = 1
        while index < len(args) and "=" in args[index]:
            index += 1
        if index < len(args) and not args[index].startswith("-"):
            return args[index:]
    return args


def run(root, argv, secondary):
    volumes = list(disk_reserves(root))
    for path, reserve in volumes:
        free = shutil.disk_usage(path).free / 2**30
        if free < reserve:
            print(f"low-load: {path} has {free:.2f} GiB free "
                  f"(minimum {reserve} GiB). Command not started.", file=sys.stderr)
            return 75
    allowed = sorted(os.sched_getaffinity(0))
    cpus = (allowed[4:6] or allowed[-2:]) if secondary else allowed[:4]
    os.sched_setaffinity(0, cpus)
    os.environ["CARGO_BUILD_JOBS"] = "1"
    os.environ["RAYON_NUM_THREADS"] = str(len(cpus))
    log = root / "target" / "low-load.log"
    args = command_args(argv)
    command = Path(args[0]).name
    if command in ("bash", "sh") and len(args) > 1 and args[1].endswith(".sh"):
        command = Path(args[1]).name
        if command == "check-native.sh" and os.environ.get("RUSTC_WRAPPER") == str(root / "tests/native-group-size.py"):
            command = "measure-native-size"
    start = time.monotonic()

    previous = None

    def record(event):
        nonlocal previous
        try:
            with open("/proc/stat") as stats:
                ticks = list(map(int, stats.readline().split()[1:9]))
            total, idle = sum(ticks), ticks[3] + ticks[4]
            if previous and total > previous[0]:
                busy = 1 - (idle - previous[1]) / (total - previous[0])
                event += f" guest_busy_pct={100 * busy:.1f}"
            previous = total, idle
            now = datetime.datetime.now().astimezone().isoformat(timespec="seconds")
            space = " ".join(f"disk{i}_free_MiB={shutil.disk_usage(p).free // 2**20}"
                             for i, (p, _) in enumerate(volumes))
            line = (f"{now} pid={os.getpid()} cmd={command!r} {event} "
                    f"elapsed={time.monotonic()-start:.1f}s {space} {snapshot()}\n")
            log.parent.mkdir(exist_ok=True)
            with log.open("a", encoding="utf-8") as out:
                out.write(line)
        except OSError:
            # Diagnostics must not change the command's result.
            pass

    record(f"start cpus={len(cpus)} slot={2 if secondary else 1}")
    try:
        child = subprocess.Popen(argv)
    except OSError as exc:
        print(exc, file=sys.stderr)
        record("spawn-failed")
        return 127 if isinstance(exc, FileNotFoundError) else 126
    for sig in (signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, lambda signum, frame: child.send_signal(signum))
    while True:
        try:
            status = child.wait(timeout=5)
            break
        except subprocess.TimeoutExpired:
            record("running")
        except KeyboardInterrupt:
            child.send_signal(signal.SIGINT)
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    record(f"exit={status} maxrss_KiB={usage.ru_maxrss} "
           f"cpu_s={usage.ru_utime + usage.ru_stime:.2f}")
    return status if status >= 0 else 128 - status


if __name__ == "__main__":
    sys.exit(main())
