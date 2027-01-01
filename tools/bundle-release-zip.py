#!/usr/bin/env python3
"""Deduplicate 5-release (8, 11, 17, 21, 25) TSV/text entries inside runtime_data ZIPs.

Two formats are supported:
  1. "flat" (zone-names.zip, legacy-zone-names.zip):
     Each line is `<tag>\\t<zone>\\t<styles...>` in release files `8`, `11`, `17`, `21`, `25`.
     Produces a single entry `releases.tsv` whose lines are `<hex_mask>\\t<original_line>`.
  2. "sectioned" (locale-display.zip, locale-qualifiers.zip, currency.zip, calendar-names.zip):
     Optional preamble before the first `@\\t` header (as in currency.zip), followed by
     `@\\t<id>\\t<parent>` sections containing data rows (`L/C/S/Q/N\\t...`).
     Produces a single entry `<prefix>releases.tsv` with `<hex_mask>\\t<original_line>`,
     grouping rows under each locale section header so every release reconstructs identical
     preamble order, section headers, and key->value mappings.
"""

import os
import locale_names
import sys
import zipfile

RELEASES = [8, 11, 17, 21, 25]


def pack_flat(zf: zipfile.ZipFile, entry_names: list[str]) -> tuple[bytes, dict[int, set[str]]]:
    line_order: list[str] = []
    line_mask: dict[str, int] = {}
    expected: dict[int, set[str]] = {}
    for idx, (rel, name) in enumerate(zip(RELEASES, entry_names)):
        bit = 1 << idx
        lines = zf.read(name).decode("utf-8").splitlines()
        expected[rel] = set(lines)
        for line in lines:
            if line not in line_mask:
                line_order.append(line)
                line_mask[line] = bit
            else:
                line_mask[line] |= bit
    out_lines = [f"{line_mask[line]:x}\t{line}" for line in line_order]
    return ("\n".join(out_lines) + "\n").encode("utf-8"), expected


def verify_flat(packed: bytes, expected: dict[int, set[str]]) -> None:
    rows = packed.decode("utf-8").splitlines()
    for idx, rel in enumerate(RELEASES):
        bit = 1 << idx
        rebuilt = set()
        for row in rows:
            mask_s, line = row.split("\t", 1)
            if int(mask_s, 16) & bit:
                rebuilt.add(line)
        if rebuilt != expected[rel]:
            raise ValueError(f"flat roundtrip mismatch for Java {rel}")


def parse_sectioned(text: str):
    """Return (preamble_lines, sections_dict[id -> (parent, rows_list)])."""
    if text.startswith("@\t"):
        preamble = []
        body = text
    else:
        idx = text.find("\n@\t")
        if idx < 0:
            return text.splitlines(), {}
        preamble = text[:idx].splitlines()
        body = text[idx + 1 :]
    sections = {}
    for block in body[2:].split("\n@\t"):
        if "\n" in block:
            header, rest = block.split("\n", 1)
            rows = [r for r in rest.splitlines() if r]
        else:
            header, rows = block, []
        sec_id, parent = header.split("\t", 1)
        sections[sec_id] = (parent, rows)
    return preamble, sections


def pack_sectioned(zf: zipfile.ZipFile, entry_names: list[str]):
    # Preamble: preserve exact per-release order by checking line masks
    # Sections: group by sec_id; within each sec_id, group identical (sec_id, parent) headers
    # and deduplicate rows with release masks.
    preambles: list[list[str]] = []
    sec_order: list[str] = []
    sec_seen: set[str] = set()
    # sec_id -> dict[parent -> mask]
    sec_headers: dict[str, dict[str, int]] = {}
    # sec_id -> (row_order, dict[row -> mask])
    sec_rows: dict[str, tuple[list[str], dict[str, int]]] = {}
    expected = {}

    for idx, (rel, name) in enumerate(zip(RELEASES, entry_names)):
        bit = 1 << idx
        text = zf.read(name).decode("utf-8")
        pre, secs = parse_sectioned(text)
        preambles.append(pre)
        expected[rel] = (
            [l for l in pre if not l.startswith("#")],
            {sid: (parent, dict(r.split("\t", 1)[0] + "\t" + r.split("\t", 2)[1] if r.count("\t") >= 2 else r for r in []) ) for sid, (parent, _) in secs.items()},
        )
        # Store exact (parent, set of rows) per section for verification
        expected_secs = {}
        for sid, (parent, rows) in secs.items():
            row_map = {}
            for r in rows:
                parts = r.split("\t", 2)
                if len(parts) == 3:
                    row_map[(parts[0], parts[1])] = parts[2]
                else:
                    row_map[(r, "")] = ""
            expected_secs[sid] = (parent, row_map)
        expected[rel] = ([l for l in pre if not l.startswith("#")], expected_secs)

        for sid, (parent, rows) in secs.items():
            if sid not in sec_seen:
                sec_seen.add(sid)
                sec_order.append(sid)
                sec_headers[sid] = {}
                sec_rows[sid] = ([], {})
            sec_headers[sid][parent] = sec_headers[sid].get(parent, 0) | bit
            rorder, rmask = sec_rows[sid]
            for r in rows:
                if r not in rmask:
                    rorder.append(r)
                    rmask[r] = bit
                else:
                    rmask[r] |= bit

    out_lines: list[str] = []
    # Preamble lines (e.g. currency.zip metadata): preserve exact order per release.
    # For currency.zip, C and R rows are sorted, so deduplicating in order preserves order if no inversions.
    pre_order: list[str] = []
    pre_mask: dict[str, int] = {}
    for idx, pre in enumerate(preambles):
        bit = 1 << idx
        for line in pre:
            if line.startswith("#"):
                continue
            if line not in pre_mask:
                pre_order.append(line)
                pre_mask[line] = bit
            else:
                pre_mask[line] |= bit
    # Verify preamble order matches every release exactly; if not, fall back to per-release emission
    pre_ok = True
    for idx, pre in enumerate(preambles):
        bit = 1 << idx
        orig = [l for l in pre if not l.startswith("#")]
        rebuilt = [l for l in pre_order if pre_mask[l] & bit]
        if rebuilt != orig:
            pre_ok = False
            break
    if pre_ok:
        for line in pre_order:
            out_lines.append(f"{pre_mask[line]:x}\t{line}")
    else:
        for idx, pre in enumerate(preambles):
            bit = 1 << idx
            for line in pre:
                if not line.startswith("#"):
                    out_lines.append(f"{bit:x}\t{line}")

    for sid in sec_order:
        for parent, hmask in sec_headers[sid].items():
            out_lines.append(f"{hmask:x}\t@\t{sid}\t{parent}")
        rorder, rmask = sec_rows[sid]
        for r in rorder:
            out_lines.append(f"{rmask[r]:x}\t{r}")

    return ("\n".join(out_lines) + "\n").encode("utf-8"), expected


def verify_sectioned(packed: bytes, expected) -> None:
    lines = packed.decode("utf-8").splitlines()
    for idx, rel in enumerate(RELEASES):
        bit = 1 << idx
        rebuilt_text = "\n".join(
            line for row in lines for mask_s, line in [row.split("\t", 1)] if int(mask_s, 16) & bit
        )
        pre, secs = parse_sectioned(rebuilt_text)
        exp_pre, exp_secs = expected[rel]
        if pre != exp_pre:
            raise ValueError(f"preamble mismatch for Java {rel}: {len(pre)} vs {len(exp_pre)}")
        if set(secs.keys()) != set(exp_secs.keys()):
            raise ValueError(f"section keys mismatch for Java {rel}")
        for sid, (parent, rows) in secs.items():
            exp_parent, exp_map = exp_secs[sid]
            if parent != exp_parent:
                raise ValueError(f"parent mismatch for Java {rel} {sid}: {parent!r} vs {exp_parent!r}")
            got_map = {}
            for r in rows:
                parts = r.split("\t", 2)
                if len(parts) == 3:
                    got_map[(parts[0], parts[1])] = parts[2]
                else:
                    got_map[(r, "")] = ""
            if got_map != exp_map:
                raise ValueError(f"rows mismatch for Java {rel} {sid}")


def repack_zip(zip_path: str, specs: list[tuple[str, str, list[str]]]) -> None:
    """Repack a ZIP in place using specs = [(mode, out_entry, [e8,e11,e17,e21,e25]), ...]."""
    orig_size = os.path.getsize(zip_path)
    entries_out: list[tuple[str, bytes]] = []
    with zipfile.ZipFile(zip_path, "r") as zf:
        for mode, out_name, names in specs:
            if mode == "flat":
                packed, exp = pack_flat(zf, names)
                verify_flat(packed, exp)
            elif mode == "sectioned":
                packed, exp = pack_sectioned(zf, names)
                verify_sectioned(packed, exp)
            else:
                raise ValueError(f"unknown mode {mode}")
            entries_out.append((out_name, packed))

    tmp_path = zip_path + ".tmp"
    with zipfile.ZipFile(tmp_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as out_zf:
        for out_name, data in entries_out:
            info = zipfile.ZipInfo(out_name)
            info.compress_type = zipfile.ZIP_DEFLATED
            out_zf.writestr(info, data)
    os.replace(tmp_path, zip_path)
    new_size = os.path.getsize(zip_path)
    print(
        f"{zip_path:42s}: {orig_size:9,d} -> {new_size:9,d} B "
        f"(saved {orig_size - new_size:9,d} B, {100 * (1 - new_size / orig_size):4.1f}%)"
    )


def main() -> int:
    targets = [
        (
            "src/runtime_data/locale-qualifiers.zip",
            [
                ("sectioned", "releases.tsv", [f"{r}.tsv" for r in RELEASES]),
                ("sectioned", "tz-releases.tsv", [f"tz-{r}.tsv" for r in RELEASES]),
            ],
        ),
        (
            "src/runtime_data/locale-display.zip",
            [("sectioned", "releases.tsv", [f"{r}.tsv" for r in RELEASES])],
        ),
        (
            "src/runtime_data/currency.zip",
            [("sectioned", "releases.tsv", [f"{r}.tsv" for r in RELEASES])],
        ),
        (
            "src/runtime_data/calendar-names.zip",
            [("sectioned", "releases.tsv", [f"{r}.tsv" for r in RELEASES])],
        ),
        (
            "src/runtime_data/zone-names.zip",
            [("flat", "releases.tsv", [str(r) for r in RELEASES])],
        ),
        (
            "src/runtime_data/legacy-zone-names.zip",
            [("flat", "releases.tsv", [str(r) for r in RELEASES])],
        ),
    ]
    for path, specs in targets:
        repack_zip(path, specs)
    locale_names.generate()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
