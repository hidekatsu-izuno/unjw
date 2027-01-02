#!/usr/bin/env python3
"""Relink one native image with a controlled change to its registration plan."""
import os
import re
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
# One representative per group in the former filesystem registration.
filesystem = (
    "rest-configuration", "el-configuration", "logging-configuration", "preferences-change", "watch-create", "file-path-text",
    "nio-check-access", "nio-standard-channel", "directory-close", "zip-output-open",
    "file-basic-open", "close-http-file", "file-attribute", "zip-fs-aliases",
    "jar-input-signing-start", "jar-url-cache-get", "resource-index",
    "resource-zip-open", "zip-file-open", "jar-names",
)
crypto = ("digest-open", "crypto-random-bytes", "rest-request", "socket-open",
          "tls-engine", "tls-open")
http = ("inet-address-create", "send-http-with-client", "poll-http", "abort-web-socket",
        "http-headers-text", "rest-cache-parse", "rest-cookie-parse", "rest-events",
        "rest-multipart")
controls = {
    "tcp": (*http, *crypto),
    "listener": (*http, *crypto),
    "classfile": ("class-file-parse-options", "class-file-frame-locals", "compose-descriptor"),
    "xml": ("dom-adopt", "xml-dsig-run"),
    "digest": crypto,
    "tools": ("java-compiler-option", "run-java-compiler", "javadoc-task",
              "java-compiler-file-at", "new-java-compiler-module-table"),
    "file": filesystem,
    "zip": filesystem,
    "resources": filesystem,
    # Restore just the four formerly indivisible groups selected by Hello.
    "hello": (
        "compare-primitive-arrays", "hash-primitive-array",
        "compare-module-versions", "read-module-descriptor", "module-descriptor-names",
        "register-reflection-metadata", "read-origin-module-descriptor", "intern-proxy-class",
        "array-identity-hash", "abstract-map-view",
        "stream-writer-for", "stream-writer-encode", "charset-aliases",
        "text-encode-known", "text-decode-known",
    ),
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
    if case in ("hello", "tcp", "listener", "classfile", "xml", "digest", "tools"):
        if len(slots) != len(controls[case]):
            sys.exit(f"stale {case} control group")
        # Classic sockets import future completion callbacks. They must
        # not cause registration of HTTP requests or WebSocket creation.
        unwanted = {
            "hello": (*controls["classfile"], *controls["tools"], *http, *crypto,
                      "rest-configuration", "el-configuration", "servlet-cookie-name",
                      "rest-uri-transform", *controls["xml"]),
            "tcp": ("send-http-with-client", "start-web-socket-with-cookies", "rest-request"),
            "listener": (*http[1:], "rest-request", "tls-open", "tls-engine"),
            "classfile": ("class-file-frame-locals", "compose-descriptor", "run-java-compiler"),
            "xml": ("xml-dsig-run", "digest-open", "tls-open"),
            "digest": ("tls-open", "socket-open"),
            "tools": ("run-javadoc",),
        }[case]
        for name in unwanted:
            if plan[indices[name]]:
                sys.exit(f"{case} unexpectedly selected {name}")
    if controls[case] == filesystem:
        if len(slots) != len(filesystem) or sum(len(groups[i-offset])-1 for i in slots) != 139:
            sys.exit("stale filesystem control group")
        if case == "resources" and {i for i in slots if plan[i]} != {indices["resource-index"]}:
            sys.exit("embedded resources unexpectedly require filesystem or ZIP services")
    if not any(plan[i] for i in slots) or all(plan[i] for i in slots):
        sys.exit(f"{case} fixture must select a proper subset of its control group")
    for i in sorted(slots):
        if not plan[i]:
            print("CONTROL ADDS", *groups[i-offset][1:], file=sys.stderr)
            plan[i] = 1
else:
    # Original full-registry comparison used by input, reflect etc.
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
    trace = (case in controls or case == "groups") and sys.platform == "linux"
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
if case == "groups" or (case in ("hello", "file", "zip", "resources", "tcp", "listener", "classfile", "xml", "digest", "tools") and selected):
    # Each non-inlined registration wrapper has a unique name. Check both
    # reachability in the control and absence when its plan bit is cleared.
    def retained(sections):
        # Rust v0 embeds the enclosing function in a closure's type. A
        # Wasmtime trampoline shared by unrelated closures can therefore
        # mention a discarded group. Match the impl method itself, whose
        # local type is defined inside the registry function (Nv).
        hosts = [s for s in sections if "register_host_group" in s
                 and re.match(r"^_RINvM(?:s[0-9a-zA-Z]*_)?Nv", s)]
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
            for symbol in sorted(s for s in sections if "register_host_group" in s
                                 and any(name in s for name in mismatches))[:3]:
                print(symbol, file=sys.stderr)
            sys.exit(f"incorrect {label} group linkage: {mismatches}")
    if case == "groups":
        for name, bit in zip(names, original[flags:]):
            print(f"GROUP {name} {'retained' if bit else 'removed'}", file=sys.stderr)
    elif case == "xml":
        if not any("unjw_xml_crypto" in symbol for symbol in baseline):
            sys.exit("XML control missing signature implementation")
        if any("unjw_xml_crypto" in symbol for symbol in selected):
            sys.exit("unexpected signature implementation in DOM-only executable")
    elif case == "hello":
        # Array comparison must not pull in the unrelated byte loop kernels.
        for operation in ("filter_bytes", "fill_strided", "append_utf8", "encode_utf8"):
            def present(sections):
                return any("unjw_kernels" in name and operation in name for name in sections)
            old, new = present(baseline), present(selected)
            print(f"KERNEL {operation} control={old} selected={new}", file=sys.stderr)
            if operation in ("filter_bytes", "fill_strided") and new:
                sys.exit(f"unexpected Hello World kernel: {operation}")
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
