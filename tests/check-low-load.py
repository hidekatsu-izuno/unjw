"""Exercise checkout-local scheduling with separate processes and fake pressure."""
from contextlib import ExitStack, contextmanager
from importlib.util import module_from_spec, spec_from_file_location
from multiprocessing import get_context
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

workspace = TemporaryDirectory()
root = Path(workspace.name)
spec = spec_from_file_location("monitor", Path(__file__).resolve().parents[1] / "tools/load-monitor.py")
monitor = module_from_spec(spec)
spec.loader.exec_module(monitor)
ctx = get_context("fork")


def pressure(path):
    return "some avg10=0.00 avg60=0.00 avg300=0.00\n"


with patch.object(Path, "read_text", pressure), patch.object(monitor, "memory") as memory:
    for mode, threshold in [("build", 10240), ("test", 6144)]:
        memory.return_value = {"MemAvailable": threshold - 1}
        assert not monitor.can_overlap(mode)
        memory.return_value = {"MemAvailable": threshold}
        assert monitor.can_overlap(mode)
    for kind, limit in [("memory", 1), ("io", 5)]:
        def stalled(path):
            return f"some avg10={limit}" if path.name == kind else pressure(path)
        with patch.object(Path, "read_text", stalled):
            assert not monitor.can_overlap("test")
    with patch.object(Path, "read_text", side_effect=OSError()):
        assert not monitor.can_overlap("test")


@contextmanager
def job(mode, key="-", headroom=True):
    start, done = ctx.Event(), ctx.Event()
    parent, child = ctx.Pipe(duplex=False)

    def worker():
        monitor.enough_headroom = lambda mode: headroom
        start.set()
        with monitor.admission(root, mode, key) as secondary:
            child.send(secondary)
            assert done.wait(10)

    proc = ctx.Process(target=worker)
    proc.start()
    try:
        assert start.wait(3)
        yield parent, done
    finally:
        done.set()
        proc.join(4)
        if proc.is_alive():
            proc.kill()
            proc.join()
        assert proc.exitcode == 0


def admitted(pipe, secondary):
    assert pipe.poll(3) and pipe.recv() is secondary


with ExitStack() as stack:
    first, release = stack.enter_context(job("build"))
    admitted(first, False)
    second, _ = stack.enter_context(job("test", "scratch"))
    admitted(second, True)
    third, _ = stack.enter_context(job("test", "other"))
    assert not third.poll(0.4)
    release.set()
    admitted(third, False)

with ExitStack() as stack:
    first, release_first = stack.enter_context(job("test", "cli"))
    admitted(first, True)
    second, release_second = stack.enter_context(job("test", "cli"))
    admitted(second, False)
    build, _ = stack.enter_context(job("build"))
    release_second.set()
    assert not build.poll(0.4)
    release_first.set()
    admitted(build, False)

with ExitStack() as stack:
    first, _ = stack.enter_context(job("test", "cli:a"))
    admitted(first, True)
    second, _ = stack.enter_context(job("test", "cli:b"))
    admitted(second, False)

for first, second, allow in [
    (("test", "cli"), ("test", "cli"), False),
    (("test", "cli:a"), ("test", "cli:a"), True),
    (("build", "-"), ("test", "cli:a"), True),
    (("build", "-"), ("build", "-"), True),
    (("test", "same"), ("test", "same"), True),
    (("test", "cli"), ("build", "-"), True),
    (("exclusive", "-"), ("test", "scratch"), True),
    (("test", "scratch"), ("exclusive", "-"), True),
    (("build", "-"), ("test", "scratch"), False),
    (("test", "scratch"), ("build", "-"), False),
]:
    with ExitStack() as stack:
        active, release = stack.enter_context(job(*first))
        admitted(active, first[0] == "test")
        waiting, _ = stack.enter_context(job(*second, headroom=allow))
        assert not waiting.poll(0.4), (first, second, allow)
        release.set()
        admitted(waiting, second[0] == "test")
print("PASS low-load job limits, shared outputs, memory and PSI admission")

# A full volume must prevent a launch in either slot, even with free memory.
with patch.object(monitor, "disk_reserves", return_value=[(root, 8)]), \
     patch.object(monitor.shutil, "disk_usage") as disk, \
     patch.object(monitor.subprocess, "Popen") as spawn, \
     patch.object(monitor.sys, "stderr"):
    disk.return_value.free = 7 * 2**30
    for secondary in [False, True]:
        assert monitor.run(root, ["true"], secondary) == 75
    spawn.assert_not_called()
print("PASS low-load disk guard in both slots")
workspace.cleanup()
