"""Shared release order and little-endian offset directories for JDK data."""

from itertools import accumulate
from pathlib import Path
from struct import pack, unpack_from

DATA = Path("src/runtime_data")
RELEASES = [8, 11, 17, 21, 25]


def directory(items):
    """Store a count and n+1 relative byte offsets, all little-endian u32."""
    offsets = list(accumulate(map(len, items), initial=0))
    return pack(f"<I{len(offsets)}I", len(items), *offsets) + b"".join(items)


def entries(blob):
    count, = unpack_from("<I", blob)
    offsets = unpack_from(f"<{count + 1}I", blob, 4)
    start = 8 + 4 * count
    assert offsets[0] == 0 and start + offsets[-1] == len(blob)
    return [blob[start + a:start + b] for a, b in zip(offsets, offsets[1:])]
