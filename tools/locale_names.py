#!/usr/bin/env python3
"""Generate the runtime display-name indexes from the masked release ZIPs.

Run from the checkout root after bundle-release-zip.py, or independently to
rebuild just these files. The ZIPs remain the source for round-trip tests.
"""

from collections import defaultdict
from itertools import accumulate
from pathlib import Path
from struct import iter_unpack, pack, unpack_from
from zipfile import ZipFile
import zlib

DATA = Path("src/runtime_data")
RELEASES = [8, 11, 17, 21, 25]
HEADER = b"JNAM\x01" + bytes(RELEASES)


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


def compress_names(rows):
    if not rows:
        return b""
    keys, masks, values = zip(*sorted(rows))
    diffs = [a - b for a, b in zip(keys, (0, *keys[:-1]), strict=True)]
    words = f"<{len(keys)}H"
    block = (pack("<H", len(keys)) + pack(words, *diffs) + bytes(masks)
             + pack(words, *map(len, values)) + b"".join(values))
    return zlib.compress(block, 9)


def expand_names(block):
    if not block:
        return
    data = zlib.decompress(block)
    n, = unpack_from("<H", data)
    keys = accumulate(unpack_from(f"<{n}H", data, 2))
    masks = data[2 + 2 * n:2 + 3 * n]
    lengths = unpack_from(f"<{n}H", data, 2 + 3 * n)
    pos = 2 + 5 * n
    for key, mask, length in zip(keys, masks, lengths, strict=True):
        yield key, mask, data[pos:pos + length]
        pos += length
    assert pos == len(data)


def names(archive, entry="releases.tsv"):
    if not __debug__:
        raise RuntimeError("Run without -O to check each round trip.")
    with ZipFile(DATA / archive) as f:
        raw = f.read(entry)
        size = f.getinfo(entry).compress_size

    # Compare with the current per-release filter, including empty sections.
    expected = [{} for _ in RELEASES]
    current = [None] * len(RELEASES)
    parents = {}
    rows = defaultdict(list)
    for line in raw.rstrip(b"\n").split(b"\n"):
        bits, kind, key, value = line.split(b"\t", 3)
        mask = int(bits, 16)
        assert 0 < mask < 1 << len(RELEASES) and len(kind) == 1
        if kind == b"@":
            locale = key
            parents.setdefault(locale, [None] * len(RELEASES))
        else:
            rows[locale].append((kind + key, mask, value))
        for i, profile in enumerate(expected):
            if mask & (1 << i):
                if kind == b"@":
                    assert key not in profile
                    parents[locale][i] = value
                    current[i] = key
                    profile[key] = (value, {})
                else:
                    assert current[i] == locale
                    dest = profile[current[i]][1]
                    assert kind + key not in dest
                    dest[kind + key] = value

    # Missing section, existing section with no parent, and a parent whose
    # section has no entries are three distinct cases.
    for profile in expected:
        for tag in profile:
            seen = set()
            while tag:
                if tag in seen or tag not in profile:
                    raise ValueError(f"invalid locale parent chain at {tag!r}")
                seen.add(tag)
                tag = profile[tag][0]

    locales = sorted(parents)
    keys = sorted({k for section in rows.values() for k, _, _ in section})
    key_ids = {k: i for i, k in enumerate(keys)}
    locale_ids = {loc: i for i, loc in enumerate(locales)}
    assert len(locales) <= 65534
    locale_ids.update({None: 65535, b"": 65534})
    links = b"".join(pack("<5H", *(locale_ids[p] for p in parents[loc])) for loc in locales)
    blocks = [compress_names([(key_ids[k], m, v) for k, m, v in rows[loc]]) for loc in locales]
    wire = directory([directory(locales), directory(keys), links, directory(blocks)])

    wire = HEADER + wire
    tags, codes, links, body = entries(wire[len(HEADER):])
    tags, codes = entries(tags), entries(codes)
    restored = [{} for _ in RELEASES]
    for loc, pids, block in zip(tags, iter_unpack("<5H", links), entries(body), strict=True):
        section = list(expand_names(block))
        for i, pid in enumerate(pids):
            if pid != 65535:
                parent = b"" if pid == 65534 else tags[pid]
                values = {codes[k]: v for k, m, v in section if m & (1 << i)}
                restored[i][loc] = (parent, values)
    assert restored == expected
    lengths = [len(zlib.decompress(b)) if b else 0 for b in blocks]
    total = sum(len(values) for profile in restored for _, values in profile.values())
    different = [tag.decode() for tag, ps in parents.items() if len(set(ps) - {None}) > 1]
    print(archive, entry, size, "->", len(wire), "expanded", len(raw), "locales", len(tags),
          "keys", len(keys), "rows", sum(map(len, rows.values())), "per-release total", total,
          "max block", max(lengths), "ja", lengths[locale_ids[b"ja|||"]],
          "different parents", different)
    return wire



def generate():
    for source, entry, output in [
        ("locale-display.zip", "releases.tsv", "locale-display.bin"),
        ("locale-qualifiers.zip", "releases.tsv", "locale-qualifiers.bin"),
        ("locale-qualifiers.zip", "tz-releases.tsv", "locale-qualifiers-tz.bin"),
    ]:
        (DATA / output).write_bytes(names(source, entry))


if __name__ == "__main__":
    generate()
