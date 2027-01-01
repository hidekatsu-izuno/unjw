"""Compare candidate encodings of the existing JDK tables entirely in memory.

Run from the checkout root with tools/low-load python3 benchmarks/measure-jdk-data.py.
Counts include lookup directories. No Rust or native executable is built.
"""

from collections import defaultdict
import sys
from pathlib import Path
import runpy
from struct import iter_unpack, pack
import zlib

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from jdk_data import DATA, RELEASES, directory, entries
from decimal_formats import decimals
from locale_names import names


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


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O to check each round trip.")
    print("zlib", zlib.ZLIB_RUNTIME_VERSION)
    constants()
    collation()
    decimals()
    names("locale-display.zip")
    names("locale-qualifiers.zip")
    names("locale-qualifiers.zip", "tz-releases.tsv")
    names("calendar-names.zip")
    print("All round trips passed.")
