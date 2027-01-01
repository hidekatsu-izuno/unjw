#!/usr/bin/env python3
"""Bundle per-release OpenJDK collator-*.zip archives into one deduplicated archive.

The packer verifies all five inputs by
reconstructing each original byte stream from the finished ZIP.

In JCOL version 2, the `collator` entry holds the shared table count, one
Java string hash per original rule string, and the release-local table IDs
and profiles. Each numbered entry stores one shared table. The weight
section starts with a big-endian u32 pair count followed by eight byte
columns (four for code points and four for weights, most significant first).
Other table fields retain their extracted layout.

Usage:
    python3 tools/collator-bundle.py src/runtime_data/collator.zip \
        8:collator-8.zip 11:collator-11.zip 17:collator-17.zip \
        21:collator-21.zip 25:collator-25.zip
"""

import hashlib
import struct
import sys
import zipfile

MAGIC = b"JCOL"
VERSION = 2
RELEASES = [8, 11, 17, 21, 25]


def parse_collator(data: bytes):
    pos = 0
    length = len(data)

    def u32() -> int:
        nonlocal pos
        if pos + 4 > length:
            raise ValueError("unexpected EOF reading u32")
        val = struct.unpack_from(">I", data, pos)[0]
        pos += 4
        return val

    def skip_text() -> None:
        nonlocal pos
        n = u32()
        end = pos + n * 2
        if end > length:
            raise ValueError("unexpected EOF reading text")
        pos = end

    table_count = u32()
    tables = []
    for _ in range(table_count):
        start = pos
        skip_text()  # rules
        pos += 6  # french(1), reorder(1), max_secondary(2), max_tertiary(2)
        if pos > length:
            raise ValueError("unexpected EOF reading table header")
        while True:
            cp = u32()
            if cp == 0xFFFFFFFF:
                break
            pos += 4  # weight
        exp_count = u32()
        for _ in range(exp_count):
            n = u32()
            pos += n * 4
        con_count = u32()
        for _ in range(con_count):
            cand_count = u32()
            for _ in range(cand_count):
                skip_text()
                pos += 5  # weight(4) + forward(1)
        if pos > length:
            raise ValueError("unexpected EOF inside table")
        tables.append(data[start:pos])

    profiles = data[pos:]
    return tables, profiles


def transpose_weights(table, *, reverse):
    # A length-prefixed UTF-16 rule and six bytes of flags and limits precede
    # sorted big-endian (code point, weight) pairs. Leave the rest untouched.
    start = 10 + 2 * struct.unpack_from(">I", table)[0]
    marker = b"\xff" * 4
    if reverse:
        count, = struct.unpack_from(">I", table, start)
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
    return table[:start] + struct.pack(">I", len(pairs) // 8) + columns + table[end + 4:]


def rules_hash(table):
    # Java String.hashCode over the original UTF-16 units.
    length, = struct.unpack_from(">I", table)
    result = 0
    for unit, in struct.iter_unpack(">H", table[4:4 + length * 2]):
        result = (31 * result + unit) & 0xffffffff
    return result


def write_bundle(path, tables, profiles):
    # Keep the release-local table IDs and profile bytes unchanged.
    header = MAGIC + bytes([VERSION]) + struct.pack(">I", len(tables))
    hashes = b"".join(struct.pack(">I", rules_hash(t)) for t in tables)
    with zipfile.ZipFile(path, "w") as archive:
        def write(name, data):
            archive.writestr(zipfile.ZipInfo(name), data, zipfile.ZIP_DEFLATED, compresslevel=9)

        write("collator", header + hashes + profiles)
        for i, table in enumerate(tables):
            write(str(i), transpose_weights(table, reverse=False))


def read_bundle(path):
    with zipfile.ZipFile(path) as archive:
        meta = archive.read("collator")
        if meta[:5] != MAGIC + bytes([VERSION]):
            raise ValueError("invalid bundle header")
        count, = struct.unpack_from(">I", meta, 5)
        tables = []
        for i in range(count):
            table = transpose_weights(archive.read(str(i)), reverse=True)
            if rules_hash(table) != struct.unpack_from(">I", meta, 9 + i * 4)[0]:
                raise ValueError("invalid rule hash")
            tables.append(table)
        return tables, meta[9 + count * 4:]


def verify_roundtrip(path, expected: dict[int, bytes]) -> None:
    pool_tables, bundle_bytes = read_bundle(path)
    pos = 0

    def u32() -> int:
        nonlocal pos
        val = struct.unpack_from(">I", bundle_bytes, pos)[0]
        pos += 4
        return val

    release_count = u32()
    if release_count != len(expected):
        raise ValueError(f"release count mismatch: {release_count} != {len(expected)}")

    for release in RELEASES:
        if u32() != release:
            raise ValueError(f"missing or out-of-order release {release}")
        tcount = u32()
        tids = [u32() for _ in range(tcount)]
        # Parse profiles section length
        pstart = pos
        pcount = u32()
        for _ in range(pcount):
            n = u32()
            pos += n * 2
            if u32() >= tcount:
                raise ValueError(f"invalid profile table for Java {release}")
            pos += 3
        profiles_raw = bundle_bytes[pstart:pos]

        rebuilt = bytearray()
        rebuilt += struct.pack(">I", len(tids))
        for tid in tids:
            rebuilt += pool_tables[tid]
        rebuilt += profiles_raw
        if bytes(rebuilt) != expected[release]:
            raise ValueError(f"roundtrip mismatch for Java {release}")

    if pos != len(bundle_bytes):
        raise ValueError(f"trailing bytes in bundle: {len(bundle_bytes) - pos}")


def main() -> int:
    if len(sys.argv) < 3:
        sys.stderr.write(__doc__ or "")
        return 2

    out_path = sys.argv[1]
    inputs = []
    for spec in sys.argv[2:]:
        rel_str, zip_path = spec.split(":", 1)
        inputs.append((int(rel_str), zip_path))

    inputs.sort()
    if [release for release, _ in inputs] != RELEASES:
        raise ValueError(f"expected one input per release: {RELEASES}")

    pool_index: dict[bytes, int] = {}
    pool_tables: list[bytes] = []
    releases: list[tuple[int, list[int], bytes]] = []
    expected: dict[int, bytes] = {}

    for release, zip_path in inputs:
        with zipfile.ZipFile(zip_path, "r") as zf:
            raw = zf.read("collator")
        expected[release] = raw
        tables, profiles = parse_collator(raw)
        ids = []
        for table in tables:
            digest = hashlib.sha256(table).digest()
            tid = pool_index.get(digest)
            if tid is None:
                tid = len(pool_tables)
                pool_index[digest] = tid
                pool_tables.append(table)
            ids.append(tid)
        releases.append((release, ids, profiles))

    out = bytearray()
    out += struct.pack(">I", len(releases))
    for release, ids, profiles in releases:
        out += struct.pack(">II", release, len(ids))
        for tid in ids:
            out += struct.pack(">I", tid)
        out += profiles

    write_bundle(out_path, pool_tables, out)
    verify_roundtrip(out_path, expected)
    print(f"Wrote {out_path}: {len(pool_tables)} unique tables for {len(releases)} releases")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
