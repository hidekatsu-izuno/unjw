"""Attach Calendar.AM_PM indices to grouped day-period.tsv without copying labels."""
from collections import defaultdict
from pathlib import Path
import sys


def encode(names, rules):
    labels = [label.removeprefix("~") for label in rules.split("\t")[2::5]]
    extra = []
    keys = []
    for name in names:
        if name == "-":
            keys.append("-")  # No display name, print the original number.
        elif not name:
            keys.append(".")  # An explicitly empty display name.
        elif name in labels:
            keys.append(chr(ord("a") + labels.index(name)))
        else:
            if name not in extra:
                extra.append(name)
            keys.append(chr(ord("A") + extra.index(name)))
    if len(keys) != 10 or any("|" in label for label in extra):
        raise ValueError(names)
    return "|".join(["".join(keys), *extra])


def attach(rows, directory):
    lookup = {}
    for version in ("17", "21", "25"):
        data = (directory / ("labels" + version)).read_text(encoding="utf-8")
        for line in data.splitlines():
            tag, *names = line.split("\t")
            lookup[version, tag] = names

    for line in rows:
        groups, rules = line.split("\t", 1)
        by_key = defaultdict(list)
        for group in groups.split(";"):
            versions, tags = group.split(":")
            indexed = defaultdict(list)
            for tag in tags.split(","):
                table = defaultdict(list)
                for version in versions.split(","):
                    table[encode(lookup[version, tag], rules)].append(version)
                for key, releases in table.items():
                    indexed[key, ",".join(releases)].append(tag)
            for (key, releases), locales in indexed.items():
                by_key[key].append(releases + ":" + ",".join(locales))
        for key, selectors in by_key.items():
            yield "\t".join([";".join(selectors), key, rules])


if __name__ == "__main__":
    for row in attach(sys.stdin.read().splitlines(), Path(sys.argv[1])):
        print(row)
