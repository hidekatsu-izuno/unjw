#!/usr/bin/env python3
"""Relink one native image with a controlled change to its registration plan."""
import os
from pathlib import Path
import subprocess
import sys

cmd = sys.argv[1:]
if "unjw_image" not in cmd or "unjw_native" not in cmd:
    os.execvp(cmd[0], cmd)

source = Path(os.environ["UNJW_NATIVE_SELECTION"])
plan = bytearray(source.read_bytes())
layout = source.with_name("groups").read_text().splitlines()
flags, offset = map(int, layout[0].split())
system = layout[1].split()
rows = [line.split() for line in layout[2:]]
symbols = [row[1] for row in rows]
groups = [[family, *names] for family, _, *names in rows]
if flags != 5 or flags + len(system) != offset or len(groups) + offset != len(plan):
    sys.exit("unexpected native group layout")
case = os.environ["UNJW_NATIVE_SIZE_CASE"]
# Restore only the formerly inseparable group. All other service slots,
# system overrides and class linkage masks must stay identical.
controls = {
    "awt": ("color-from-hsb", "numeric-description", "affine", "area-operation",
            "gradient-raster", "graphics-image", "graphics-add-segment", "font-bounds-tracked"),
    "jdbc": ("sql-date-time-compose", "rowset-xml-load"),
    "icc": ("image-icc-data", "image-icc-edit", "image-icc-identify"),
    "base64": ("base64-encode", "base64-decode", "base64-separator",
               "base64-stream-read", "base64-stream-write"),
    "sampled": ("sampled-inspect", "sampled-encode", "sampled-convert", "sampled-resample"),
    "midi": ("midi-header", "midi-track", "midi-packet"),
}
enabled = [names[0] for slot, (_, *names) in enumerate(groups, offset) if plan[slot]]
print("SELECTED", *enabled, file=sys.stderr)
original = bytes(plan)
if case == "groups":
    if not plan[3] or plan[0] or sys.platform != "linux":
        sys.exit("group audit needs a Linux command host")
    # The input probe already selects a command host. Retain exactly the
    # same host, class linkage and process exit settings in both images.
    plan[flags:] = bytes([1]) * (len(plan) - flags)
elif case in controls:
    indices = {name: slot for slot, (_, *names) in enumerate(groups, offset) for name in names}
    slots = {indices[name] for name in controls[case]}
    if not any(plan[i] for i in slots) or all(plan[i] for i in slots):
        sys.exit(f"{case} fixture must select a proper subset of its control group")
    for i in sorted(slots):
        if not plan[i]:
            print("CONTROL ADDS", *groups[i-offset][1:], file=sys.stderr)
            plan[i] = 1
else:
    # Original full-registry comparison used by hello, input, reflect etc.
    plan[4] = 0x7f
    if plan[1] and not plan[0]:
        plan[flags:offset] = bytes([1]) * (offset - flags)
    families = {g[0] for i, g in enumerate(groups, offset) if plan[i]} | {"base"}
    for i, group in enumerate(groups, offset):
        if group[0] != "shared" and group[0] in families:
            plan[i] = 1
control = source.with_name("control.groups")
control.write_bytes(plan)
output = Path(next(a.removeprefix("--emit=link=") for a in cmd if a.startswith("--emit=link=")))

def link(selection):
    # Inspect retained text sections on Linux without changing symbol stripping.
    args = cmd.copy()
    link_map = source.with_name("link.map")
    trace = (case in controls or case in ("groups", "hello")) and sys.platform == "linux"
    if trace:
        args.append(f"-Clink-arg=-Wl,-Map={link_map}")
    subprocess.run(args, close_fds=False, env=dict(os.environ, UNJW_NATIVE_SELECTION=str(selection)), check=True)
    symbols = set()
    if trace:
        if selection == source and (destination := os.getenv("UNJW_NATIVE_LINK_MAP")):
            import shutil
            shutil.copyfile(link_map, destination)
        with link_map.open(errors="replace") as lines:
            for line in lines:
                if ".text." in line and "unjw" in line:
                    symbols.add(line.split(".text.", 1)[1].split(")")[0].strip())
    return output.stat().st_size, symbols

before, baseline = link(control)
after, selected = link(source)
if case == "groups" or (case == "hello" and selected):
    # Each non-inlined registration wrapper has a unique name. Check both
    # reachability in the control and absence when its plan bit is cleared.
    def retained(sections):
        hosts = [s for s in sections if "register_host_group" in s]
        systems = [s for s in sections if "system_group_" in s]
        return ([any(name in s for s in systems) for name in system] +
                [any(f"{len(name)}{name}19register_host_group" in s for s in hosts)
                 for name in symbols])

    names = system + symbols
    for label, sections, bitmap in [("control", baseline, plan), ("selected", selected, original)]:
        observed = retained(sections)
        mismatches = [name for name, want, found in zip(names, bitmap[flags:], observed)
                      if bool(want) != found]
        print(f"AUDIT {label}: {sum(observed)}/{len(names)} callbacks retained", file=sys.stderr)
        if mismatches:
            for symbol in sorted(s for s in sections if "register_host_group" in s)[:3]:
                print(symbol, file=sys.stderr)
            sys.exit(f"incorrect {label} group linkage: {mismatches}")
    if case == "groups":
        for name, bit in zip(names, original[flags:]):
            print(f"GROUP {name} {'retained' if bit else 'removed'}", file=sys.stderr)
    else:
        # Generic drop/error helpers can mention unrelated domain types.
        # Check the registration wrappers above and the compiler entry points.
        for symbol in selected:
            if "dynamic_class" in symbol and any(name in symbol for name in
                    ("compile_builtin_dispatch", "compile_image", "compile_linked_entry")):
                sys.exit(f"unexpected Hello World dependency: {symbol[:240]}")
elif baseline:
    removed = baseline - selected
    if case == "jdbc" and not any("unjw_jdbc6rowset" in s for s in removed):
        sys.exit("date-only JDBC probe did not remove the WebRowSet codec")
    print(f"TEXT removed={len(removed)}", file=sys.stderr)
    for symbol in sorted(removed):
        if any(key in symbol for key in ("unjw_image", "unjw_audio", "unjw_awt",
                                          "image_io3icc", "archive6base64", "midi_file", "archive7sampled")):
            print(f"REMOVED {symbol[:200]}", file=sys.stderr)
print(f"GROUPS control={before} selected={after} saved={before-after} bytes", file=sys.stderr)
