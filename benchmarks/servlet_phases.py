"""Summarize synchronous Servlet dispatch traces, without timing the client."""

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
        phases["isolated_count"] = isolated
    for phase in ("prepare", "admission", "queue", "guest", "finish"):
        samples = sorted(map(int, re.findall(rf"\b{phase}_us=(\d+)", trace)))
        if samples:
            phases[phase] = (median(samples), samples[math.ceil(.99 * len(samples)) - 1])
    return phases
