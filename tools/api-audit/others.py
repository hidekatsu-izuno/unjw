# SPDX-License-Identifier: Apache-2.0
"""Join the original gap inventory with javac references and successful test evidence."""
import csv
import io
from collections import Counter
from pathlib import Path
import re
import subprocess
import tempfile
import xml.etree.ElementTree as ET
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

DOCS = Path("docs/api-audit")
MODULE = Path("java/others")
SOURCES = MODULE / "src/test/java/others"
REPORTS = MODULE / "target/surefire-reports"
KEY = ("kind", "class", "name", "descriptor")
COLUMNS = "id platform module package class kind name descriptor level".split()
GAP = {"none", "indirect"}


def key(row):
    return tuple(row[k] for k in KEY)


def test_evidence(sources):
    traces = {}
    classpath = None
    for source in sources:
        if not source.name.endswith("Test.java"):
            continue
        relative = source.relative_to(SOURCES)
        suite_name = ".".join(relative.with_suffix("").parts)
        report = REPORTS / f"TEST-others.{suite_name}.xml"
        if not report.exists() or report.stat().st_mtime < source.stat().st_mtime:
            raise ValueError(f"Missing or stale report for {source}")
        suite = ET.parse(report).getroot()
        if not suite.findall("testcase") or any(int(suite.attrib[k]) for k in ("failures", "errors", "skipped")):
            raise ValueError(f"Expected passing tests in {report}")
        properties = {p.get("name"): p.get("value") for p in suite.findall("properties/property")}
        if properties.get("others.audit") != "true":
            raise ValueError(f"Rerun clean test with -Dothers.audit=true for {report}")
        classpath = properties["java.class.path"]
        lines = source.read_text().splitlines()
        for case in suite.findall("testcase"):
            for entry in case.findtext("system-out", "").splitlines():
                if entry.startswith("others-invoked\t"):
                    _, owner, name, descriptor = entry.split("\t")
                    member = ("method", owner, name, descriptor)
                    category = "runtime-invocation"
                elif entry.startswith("others-read\t"):
                    _, owner, name, descriptor = entry.split("\t")
                    member = ("field", owner, name, descriptor)
                    category = "runtime-field"
                elif entry.startswith("others-type\t"):
                    _, owner = entry.split("\t")
                    member = ("class", owner, "", "")
                    category = "runtime-type"
                elif entry.startswith("others-instance\t"):
                    _, owner = entry.split("\t")
                    member = ("class", owner, "", "")
                    category = "runtime-instance"
                else:
                    continue
                # Surefire includes injected parameter types, e.g. a JUnit @TempDir Path.
                # Still require a single matching method declaration in this source.
                method = re.sub(r"\([^()]*\)$", "", case.attrib["name"])
                declaration = re.compile(r"\bvoid\s+" + re.escape(method) + r"\s*\(")
                line, = [n for n, text in enumerate(lines, 1) if declaration.search(text)]
                traces[member] = (category, "test", relative.as_posix(), line, method)
    if not traces or not classpath:
        raise ValueError("No reflective invocation evidence in test reports")
    return classpath, traces


def scan(sources, classpath):
    result = {}
    units = set()
    with tempfile.TemporaryDirectory() as directory:
        batch = Path(directory) / "batch.tsv"
        refs = Path(directory) / "refs.tsv"
        batch.write_text("\t".join([classpath, *map(str, sources)]) + "\n")
        subprocess.run(["tools/low-load", "--test", "others-analysis", "java",
                        "tools/api-audit/Evidence.java", batch, refs], check=True)
        with refs.open() as stream:
            for row in csv.reader(stream, delimiter="\t", quoting=csv.QUOTE_NONE):
                tag, path, *fields = row
                if tag == "unit":
                    if fields != ["0", "0"]:
                        raise ValueError(f"Unresolved references in {path}: {fields}")
                    units.add(Path(path))
                    continue
                line, _, method, kind, owner, name, desc, context = fields
                # javac exposes T.class as a synthetic field named "class".
                if kind == "field" and name == "class":
                    continue
                if kind not in ("method", "field") or Path(path).name == "ConstantValueTest.java":
                    continue
                for member, category in [((kind, owner, name, desc), kind + "-reference"),
                                         (("class", owner, "", ""), "member-reference")]:
                    if member not in result or context == "assert" and result[member][1] != "assert":
                        result[member] = (category, context, Path(path).relative_to(SOURCES).as_posix(), line, method)
    if units != set(sources):
        raise ValueError("Incomplete javac scan")
    return result


def main():
    with ZipFile(DOCS / "api-audit.zip") as archive:
        with archive.open("gaps.tsv") as stream:
            rows = list(csv.DictReader(io.TextIOWrapper(stream, encoding="utf-8"), delimiter="\t"))
    sources = sorted(SOURCES.rglob("*.java"))
    classpath, runtime = test_evidence(sources)
    examples = scan(sources, classpath)
    for member, trace in runtime.items():
        examples.setdefault(member, trace)
        if member[0] in ("method", "field"):
            examples.setdefault(("class", member[1], "", ""), ("member-reference", *trace[1:]))
    values = MODULE / "src/test/resources/others/constants.tsv"
    constants = {tuple(line.split("\t")[:2]) for line in values.read_text().splitlines()[2:]}
    output = io.StringIO()
    writer = csv.writer(output, delimiter="\t", lineterminator="\n")
    writer.writerow(COLUMNS + ["additional_evidence", "context", "file", "line", "method"])
    counts, pending, totals = Counter(), Counter(), Counter()
    for row in rows:
        item = examples.get(key(row))
        if not item and row["kind"] == "field" and (row["class"], row["name"]) in constants:
            item = ("value-check", "assert", "ConstantValueTest.java", "", "readsValueFromRuntime")
        if not item:
            item = ("pending", "", "", "", "")
        writer.writerow([row[k] for k in COLUMNS] + list(item))
        if row["level"] in GAP:
            totals[row["kind"]] += 1
            counts[item[0]] += 1
            if item[0:2] == ("method-reference", "assert"):
                counts["assert"] += 1
            if item[0] == "pending":
                pending[row["platform"], row["kind"]] += 1
        elif item[0] == "pending":
            pending[row["level"]] += 1
    if not counts["runtime-invocation"] or not counts["runtime-instance"]:
        raise ValueError("No runtime signatures matched the gap inventory")
    document = DOCS / "README.md"
    intro, separator, _ = document.read_text().partition("| メソッド | アサーション内")
    if not separator:
        raise ValueError("Missing supplemental evidence table")
    methods = counts["method-reference"] + counts["runtime-invocation"]
    fields = counts["field-reference"] + counts["value-check"] + counts["runtime-field"]
    classes = counts["member-reference"] + counts["runtime-instance"] + counts["runtime-type"]
    total = methods + fields + classes
    table = f"""| メソッド | アサーション内 {counts['assert']:,} 件、その他の直接参照 {counts['method-reference']-counts['assert']:,} 件、実行記録 {counts['runtime-invocation']:,} 件 | {methods:,} | {totals['method']-methods:,} |
| フィールド | 直接参照 {counts['field-reference']:,} 件、定数照合 {counts['value-check']:,} 件、実行時のフィールド検証 {counts['runtime-field']:,} 件 | {fields:,} | {totals['field']-fields:,} |
| 型 | メンバー参照 {counts['member-reference']:,} 件、実行時のインスタンス検証 {counts['runtime-instance']:,} 件、実行時の型トークン検証 {counts['runtime-type']:,} 件 | {classes:,} | {totals['class']-classes:,} |
| 合計 | | {total:,} | {counts['pending']:,} |

未参照メソッドの内訳は JDK {pending['JDK','method']:,} 件、Jakarta {pending['Jakarta','method']:,} 件。元の「使用のみ」9,655 件と「検証候補 1 単位」9,046 件はこの表の対象外で、追加の参照例がないものがそれぞれ {pending['use']:,} 件、{pending['single']:,} 件残る。
"""
    with ZipFile(DOCS / "others.zip", "w") as archive:
        archive.writestr(ZipInfo("others.tsv"), output.getvalue().encode(), compress_type=ZIP_DEFLATED)
    document.write_text(intro + table)
    print(table)


if __name__ == "__main__":
    main()
