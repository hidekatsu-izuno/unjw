#!/usr/bin/env python3
"""Pack decimal-formats.tsv and decimal-symbols-extra.tsv into runtime-tables.zip.

Run from the checkout root after updating either input. Other ZIP members
retain their order, metadata and uncompressed contents. No JDK is needed.
"""

from struct import iter_unpack, pack
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import zlib

from jdk_data import DATA, RELEASES, directory, entries

HEADER = b"JDEC\x01" + bytes(RELEASES)
MEMBER = "decimal-formats.bin"
MISSING = 0xffff


def insert(table, key, row):
    # nn-NO can occur twice in the same release.
    if key[0] not in RELEASES or table.setdefault(key, row) != row:
        raise ValueError(f"invalid release or conflicting decimal rows for {key}")


def decimals():
    extras = DATA / "decimal-symbols-extra.tsv"
    overrides = {}
    for line in extras.read_text(encoding="utf-8").splitlines():
        version, tag, minus, separator, grouping = line.split("\t")
        insert(overrides, (int(version), tag), (int(minus), int(separator), int(grouping)))

    raw = (DATA / "decimal-formats.tsv").read_bytes()
    source = {}
    for line in raw.decode().splitlines():
        version, tag, chars, *fields = line.split("\t")
        key = int(version), tag
        if len(chars.encode("utf-16-be")) != 12 or len(chars) != 6 or len(fields) != 10:
            raise ValueError(f"invalid decimal data for {key}")
        default = (ord("-"), ord(";"), ord(chars[2]))
        insert(source, key, (chars, *fields, *overrides.get(key, default)))
    if overrides.keys() - source.keys() or any((v, "und") not in source for v in RELEASES):
        raise ValueError("unmatched decimal overrides or missing root")

    tags = sorted({tag for _, tag in source})
    rows = sorted(set(source.values()))
    values = sorted({s for row in rows for s in row[:11]})
    ids = {row: i for i, row in enumerate(rows)}
    strings = {s: i for i, s in enumerate(values)}
    if len(rows) > MISSING:
        raise ValueError("decimal row ID overflow")
    wire = HEADER + directory([
        directory([tag.encode() for tag in tags]),
        b"".join(pack("<5H", *(ids.get(source.get((v, tag)), MISSING) for v in RELEASES))
                 for tag in tags),
        directory([s.encode() for s in values]),
        b"".join(pack("<14H", *(strings[s] for s in row[:11]), *row[11:]) for row in rows),
    ])
    tags, index, pool, records = entries(wire[len(HEADER):])
    values = [s.decode() for s in entries(pool)]
    rows = [tuple(values[i] for i in rec[:11]) + rec[11:] for rec in iter_unpack("<14H", records)]
    restored = {}
    for tag, row in zip(entries(tags), iter_unpack("<5H", index), strict=True):
        for version, slot in zip(RELEASES, row, strict=True):
            if slot != MISSING:
                restored[version, tag.decode()] = rows[slot]
    if restored != source:
        raise ValueError("decimal format round trip failed")
    # ZIP uses raw DEFLATE without the six-byte zlib wrapper.
    print("decimal symbols", len(zlib.compress(raw, 9)) - 6 + extras.stat().st_size,
          "->", len(zlib.compress(wire, 9)) - 6, "uncompressed", len(wire),
          "keys", len(source), "rows", len(rows))
    return wire


def generate():
    wire = decimals()
    path = DATA / "runtime-tables.zip"
    with ZipFile(path) as archive:
        members = [(entry, archive.read(entry)) for entry in archive.infolist()]
    tmp = path.with_suffix(".zip.tmp")
    with ZipFile(tmp, "w") as archive:
        for entry, data in members:
            if entry.filename in ("decimal-formats.tsv", MEMBER):
                entry, data = ZipInfo(MEMBER), wire
            archive.writestr(entry, data, ZIP_DEFLATED, compresslevel=9)
    with ZipFile(tmp) as archive:
        if archive.read(MEMBER) != wire or archive.testzip() is not None:
            raise ValueError("invalid runtime tables archive")
    tmp.replace(path)


if __name__ == "__main__":
    generate()
