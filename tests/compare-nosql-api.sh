#!/usr/bin/env bash
# The guest JAR contains no copy of the Jakarta NoSQL API.
set -euo pipefail
cd "$(dirname "$0")/.."
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_NOSQL_API:-$repo/jakarta/nosql/jakarta.nosql-api/1.0.0/jakarta.nosql-api-1.0.0.jar}
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 - "$api" "$work" <<'PYTHON'
from pathlib import Path
import sys, zipfile
with zipfile.ZipFile(sys.argv[1]) as jar:
    types = sorted(n[:-6].replace("/", ".").replace("$", ".") + ".class"
                   for n in jar.namelist() if n.startswith("jakarta/nosql/")
                   and n.endswith(".class") and not n.endswith("package-info.class"))
assert len(types) == 29, types
probe = Path("tests/fixtures/NoSqlApiProbe.java").read_text()
Path(sys.argv[2], "NoSqlApiProbe.java").write_text(probe.replace("/* PUBLIC_TYPES */", ", ".join(types)))
PYTHON
cp tests/fixtures/NoSqlInvocationProbe.java "$work/"
java -cp "$api" tests/fixtures/GenerateNoSqlCalls.java >> "$work/NoSqlInvocationProbe.java"
if (($# == 0)); then set -- 17 21 25; fi
for probe in NoSqlApiProbe NoSqlInvocationProbe; do
    source="$work/$probe.java"
    javac --release 17 -proc:none -cp "$api" -d "$work/$probe" "$source"
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
    java -cp "$work/$probe.jar:$api" "$probe" >"$work/expected"
    for version in "$@"; do
        "$cli" run --allow-dir "" --allow-outgoing "" --java-version "$version" "$work/$probe.jar" >"$work/actual"
        if [[ $probe == NoSqlApiProbe ]]; then
            # Reflection does not specify member order. Preserve invocation order in the other probe.
            LC_ALL=C sort -o "$work/expected" "$work/expected"
            LC_ALL=C sort -o "$work/actual" "$work/actual"
        fi
        diff -u "$work/expected" "$work/actual"
        echo "PASS Jakarta NoSQL 1.0 $probe (Java $version)"
    done
done
