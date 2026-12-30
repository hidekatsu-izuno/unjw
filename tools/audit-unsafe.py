#!/usr/bin/env python3
"""Inventory literal Rust unsafe sites, including inactive OS configurations.

A review aid for the source tree, not a parser or a replacement for rustc
lints. Check --locations for hits in string literals or block comments.
"""
import argparse
from collections import Counter, defaultdict
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
COLUMNS = ("block", "fn", "extern", "fn_type", "trait", "impl")
SITE = re.compile(
    r'\bunsafe\s*(?:(?P<block>\{)|(?P<trait>trait\b)|(?P<impl>impl\b)|'
    r'(?:extern\s*(?:"[^"]*"\s*)?)?(?:(?P<fn>fn\s+\w+)|(?P<fn_type>fn\s*\())|'
    r'(?P<extern>extern\b))'
)


def inventory(revision):
    args = ["git", "grep", "-n", "-w", "unsafe"]
    if revision:
        args.append(revision)
    else:
        args.insert(2, "--untracked")
    args.extend(["--", "*.rs", ":(exclude)third_party/**"])
    result = subprocess.run(args, cwd=ROOT, capture_output=True, text=True)
    if result.returncode not in (0, 1):
        raise SystemExit(result.stderr)
    for row in result.stdout.splitlines():
        if revision:
            row = row.removeprefix(revision + ":")
        path, line, source = row.split(":", 2)
        for match in SITE.finditer(source.partition("//")[0]):
            yield path, line, match.lastgroup


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rev", help="compare against a git revision by running once per revision")
    parser.add_argument("--check", action="store_true", help="check block justifications and unsafe function contracts")
    parser.add_argument("--locations", action="store_true", help="print each location")
    args = parser.parse_args()
    if args.check and args.rev:
        parser.error("--check reads the working tree only")
    files = defaultdict(Counter)
    missing = []
    current = None
    for path, line, kind in inventory(args.rev):
        files[path][kind] += 1
        if args.check and kind in ("block", "impl", "fn"):
            if current != path:
                current = path
                lines = (ROOT / path).read_text().splitlines()
            start = int(line) - 1
            if kind == "fn":
                docs = []
                for source in reversed(lines[:start]):
                    if not source.lstrip().startswith("///"):
                        break
                    docs.append(source.lstrip()[3:].strip())
                if "# Safety" not in docs or not any(docs[:docs.index("# Safety")]):
                    missing.append(f"{path}:{line}: missing # Safety contract")
            elif not any(s.lstrip().startswith("// SAFETY:") for s in lines[max(0, start - 4):start]):
                missing.append(f"{path}:{line}: missing // SAFETY: for {kind}")
        if args.locations:
            print(f"{path}:{line}: {kind}")
    if missing:
        raise SystemExit("\n".join(missing))
    if not args.locations:
        print("\t".join(("module", *COLUMNS)))
        files["TOTAL"] = sum(files.values(), Counter())
        for path, counts in files.items():
            print("\t".join([path] + [str(counts[k]) for k in COLUMNS]))


if __name__ == "__main__":
    main()
