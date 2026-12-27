"""Summarize synchronous Servlet dispatch traces, without timing the client."""

from collections import Counter
import math
import re
from statistics import median


def dispatch_phases(log, offset):
    # Only sample synchronous batches. A parked reduction spans two calls into
    # the guest and its time cannot be assigned to a single dispatch.
    with log.open("rb") as stream:
        stream.seek(offset)
        trace = stream.read().decode(errors="replace")
    phases = {}
    isolated = trace.count("unjw isolated pending=")
    if isolated:
        grouped = len(re.findall(r"unjw isolated pending=\d+ requests=2", trace))
        phases["isolated_count"] = isolated + grouped
        phases["grouped_handoffs"] = grouped
    widths = Counter(map(int, re.findall(r"unjw throughput lanes=(\d+)", trace)))
    if widths:
        phases["sampled_windows"] = dict(sorted(widths.items()))
        phases["last_best"] = int(re.findall(r"unjw throughput .*? best=(\d+)", trace)[-1])
    for phase in ("prepare", "admission", "queue", "handoff", "guest", "finish",
                  "setup_cpu", "guest_cpu", "finish_cpu"):
        samples = sorted(map(int, re.findall(rf"\b{phase}_us=(\d+)", trace)))
        if samples:
            phases[phase] = (median(samples), samples[math.ceil(.99 * len(samples)) - 1])
    return phases
