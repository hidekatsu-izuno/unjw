"""Compare candidate encodings of the existing JDK tables entirely in memory.

Run from the checkout root with tools/low-load python3 benchmarks/measure-jdk-data.py.
Counts include lookup directories. No Rust or native executable is built.
"""

from collections import defaultdict
from itertools import accumulate
from pathlib import Path
import runpy
from struct import iter_unpack, pack, unpack_from
from zipfile import ZipFile
import zlib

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


def constants():
    files = [DATA / f"{name}-constants.tsv" for name in ("platform", "rest")]
    source = defaultdict(list)
    for path in files:
        for line in path.read_bytes().splitlines():
            if line.startswith(b"#"):
                continue
            owner, name, desc, flags, bits, releases = line.split(b"\t")
            if desc != b"Ljava/lang/String;":
                bits = bits.zfill(16 if desc in (b"J", b"D") else 8)
            mask = sum(1 << RELEASES.index(int(r)) for r in releases.split(b","))
            source[owner].append((name, desc, int(flags, 16), bytes.fromhex(bits.decode()), mask))

    owners = sorted(source)
    fields = [row for owner in owners for row in source[owner]]
    names, descs, values = [sorted({row[i] for row in fields}) for i in (0, 1, 3)]
    name_ids = {s: i for i, s in enumerate(names)}
    value_ids = {s: i for i, s in enumerate(values)}
    groups = []
    for owner in owners:
        groups.append(b"".join(
            pack("<HBHHB", name_ids[n], descs.index(d), a, value_ids[v], mask)
            for n, d, a, v, mask in source[owner]
        ))
    wire = directory([directory(items) for items in (owners, names, descs, values, groups)])
    owners, names, descs, values, groups = map(entries, entries(wire))
    restored = {
        owner: [(names[n], descs[d], a, values[v], m)
                for n, d, a, v, m in iter_unpack("<HBHHB", group)]
        for owner, group in zip(owners, groups, strict=True)
    }
    assert restored == source
    print("constants", sum(path.stat().st_size for path in files), "->", len(wire),
          "classes", len(owners), "fields", len(fields), "all five", sum(r[4] == 31 for r in fields))


def collation():
    path = DATA / "collator.zip"
    bundle = runpy.run_path("tools/collator-bundle.py")
    transpose_weights = bundle["transpose_weights"]
    tables, profiles = bundle["read_bundle"](path)
    header = b"JCOL\x01" + pack(">I", len(tables)) + profiles
    raw = header[:9] + b"".join(tables) + profiles
    print("collator", path.stat().st_size, "zlib baseline", len(zlib.compress(raw, 9)),
          "expanded", len(raw), "tables", len(tables),
          "metadata", len(header), "smallest", min(map(len, tables)), "largest", max(map(len, tables)))
    for transpose in (False, True):
        payloads = [transpose_weights(t, reverse=False) for t in tables] if transpose else tables
        wire = directory([zlib.compress(b, 9) for b in [header, *payloads]])
        meta, *decoded = map(zlib.decompress, entries(wire))
        if transpose:
            decoded = [transpose_weights(t, reverse=True) for t in decoded]
        assert meta[:9] + b"".join(decoded) + meta[9:] == raw
        print("  columns" if transpose else "  split", len(wire))


def decimals():
    with ZipFile(DATA / "runtime-tables.zip") as archive:
        table = "decimal-formats.tsv"
        size = archive.getinfo(table).compress_size
        lines = archive.read(table).decode().splitlines()
    extras = DATA / "decimal-symbols-extra.tsv"
    overrides = {}
    for line in extras.read_text(encoding="utf-8").splitlines():
        version, tag, *other = line.split("\t")
        overrides[int(version), tag] = tuple(map(int, other))

    source = {}
    for line in lines:
        version, tag, chars, *fields = line.split("\t")
        key = int(version), tag
        default = (ord("-"), ord(";"), ord(chars[2]))
        row = (chars, *fields, *overrides.get(key, default))
        assert len(chars) == 6 and len(row) == 14
        # Multiple locales can produce the same tag (nn-NO).
        assert key not in source or source[key] == row
        source[key] = row

    tags = sorted({tag for v, tag in source})
    rows = sorted(set(source.values()))
    values = sorted({s for row in rows for s in row[:11]})
    ids = {row: i for i, row in enumerate(rows)}
    strings = {s: i for i, s in enumerate(values)}
    assert len(rows) < 65535
    wire = directory([
        directory([tag.encode() for tag in tags]),
        b"".join(pack("<5H", *(ids.get(source.get((v, tag)), 65535) for v in RELEASES))
                 for tag in tags),
        directory([s.encode() for s in values]),
        b"".join(pack("<14H", *(strings[s] for s in row[:11]), *row[11:]) for row in rows),
    ])
    compressed = zlib.compress(wire, 9)
    tags, index, pool, records = entries(zlib.decompress(compressed))
    values = [s.decode() for s in entries(pool)]
    rows = [tuple(values[i] for i in rec[:11]) + rec[11:] for rec in iter_unpack("<14H", records)]
    restored = {}
    for tag, row in zip(entries(tags), iter_unpack("<5H", index), strict=True):
        for version, slot in zip(RELEASES, row, strict=True):
            if slot != 65535:
                restored[version, tag.decode()] = rows[slot]
    assert restored == source
    print("decimal symbols", size + extras.stat().st_size, "->", len(compressed),
          "uncompressed", len(wire), "keys", len(source), "rows", len(rows))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O to check each round trip.")
    print("zlib", zlib.ZLIB_RUNTIME_VERSION)
    constants()
    collation()
    decimals()
    names = runpy.run_path("tools/locale_names.py")["names"]
    names("locale-display.zip")
    names("locale-qualifiers.zip")
    names("locale-qualifiers.zip", "tz-releases.tsv")
    names("calendar-names.zip")
    print("All round trips passed.")
