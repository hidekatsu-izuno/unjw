#!/usr/bin/env python3
"""List JNI function coverage and optionally emit a C check of the live tables."""
import argparse
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]


def slots(header, name, reserved):
    body = header.split(f"struct {name} {{", 1)[1].split("};", 1)[0]
    methods = re.findall(r"\(\s*JNICALL\s*\*\s*(\w+)\s*\)", body)
    if len(set(methods)) != len(methods) or body.count(";") != reserved + len(methods):
        raise ValueError(f"Unexpected {name} declaration in jni.h")
    return methods


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("header", type=Path, help="JDK include/jni.h")
    parser.add_argument("--emit", type=Path, help="write a JDK 25 C test header")
    args = parser.parse_args()
    header = args.header.read_text()
    source = (ROOT / "crates/unjw-native-access/src/jni.rs").read_text()
    native = set(re.findall(r"^\s*t\.(\w+)\s*=\s*Some\(", source, re.M))
    invocation = set(re.findall(r"^\s*([A-Z]\w*):\s*Some\(", source, re.M))
    for key, name in [("is_virtual_thread", "IsVirtualThread"),
                      ("get_string_utf_length_as_long", "GetStringUTFLengthAsLong")]:
        if re.search(rf"^\s*{key}:\s*Some\(", source, re.M):
            native.add(name)
    code = ["#include <stddef.h>", "static int matches_tables(JNIEnv *env, JavaVM *vm) {"]
    for name, var, reserved, size, ready in [
        ("JNINativeInterface_", "env", 4, 236, native),
        ("JNIInvokeInterface_", "vm", 3, 8, invocation),
    ]:
        methods = slots(header, name, reserved)
        missing = [m for m in methods if m not in ready]
        print(f"{name}: {len(methods)-len(missing)}/{len(methods)} bound, {len(missing)} missing")
        if not args.emit:
            print(" ".join(missing))
            continue
        if len(methods) + reserved != size or ready.difference(methods):
            raise ValueError(f"Expected JDK 25 slots for {name}")
        for index, method in enumerate(methods, reserved):
            code.append(f'    _Static_assert(offsetof(struct {name}, {method}) == {index} * sizeof(void *), "{method}");')
            op = "==" if method in ready else "!="
            code.append(f"    if ((*{var})->{method} {op} NULL) return 0;")
    if args.emit:
        args.emit.write_text("\n".join([*code, "    return 1;", "}", ""]))


if __name__ == "__main__":
    main()
