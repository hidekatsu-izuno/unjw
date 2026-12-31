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


def transpose_weights(table, *, reverse):
    # A length-prefixed UTF-16 rule and six bytes of flags and limits precede
    # sorted big-endian (code point, weight) pairs. Leave the rest untouched.
    start = 10 + 2 * unpack_from(">I", table)[0]
    marker = b"\xff" * 4
    if reverse:
        count, = unpack_from(">I", table, start)
        pos = start + 4
        columns = [table[pos + i * count:pos + (i + 1) * count] for i in range(8)]
        pairs = b"".join(map(bytes, zip(*columns)))
        return table[:start] + pairs + marker + table[pos + 8 * count:]
    end = start
    while table[end:end + 4] != marker:
        if end >= len(table):
            raise ValueError("missing end of collation weights")
        end += 8
    pairs = table[start:end]
    columns = b"".join(pairs[i::8] for i in range(8))
    return table[:start] + pack(">I", len(pairs) // 8) + columns + table[end + 4:]


def collation():
    path = DATA / "collator.zip"
    with ZipFile(path) as archive:
        raw = archive.read("collator")
    assert raw.startswith(b"JCOL\x01")
    parse = runpy.run_path("tools/collator-bundle.py")["parse_collator"]
    tables, profiles = parse(raw[5:])
    header = raw[:9] + profiles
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
                    dest = profile[current[i]][1]
                    assert kind + key not in dest
                    dest[kind + key] = value

    # Missing section, existing section with no parent, and a parent whose
    # section has no entries are three distinct cases.
    locales = sorted(parents)
    keys = sorted({k for section in rows.values() for k, _, _ in section})
    key_ids = {k: i for i, k in enumerate(keys)}
    locale_ids = {loc: i for i, loc in enumerate(locales)}
    assert len(locales) <= 65534
    locale_ids.update({None: 65535, b"": 65534})
    links = b"".join(pack("<5H", *(locale_ids[p] for p in parents[loc])) for loc in locales)
    blocks = [compress_names([(key_ids[k], m, v) for k, m, v in rows[loc]]) for loc in locales]
    wire = directory([directory(locales), directory(keys), links, directory(blocks)])

    tags, codes, links, body = entries(wire)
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
