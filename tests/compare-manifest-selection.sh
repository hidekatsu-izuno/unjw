#!/usr/bin/env bash
# Compare the selected launch class, package attributes and JarFile's own lookup.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work" tests/fixtures/ManifestSelectionProbe.java
cd "$work"
mkdir data
python3 - <<'PY'
from pathlib import Path
import warnings
from zipfile import ZipFile
canonical = "META-INF/MANIFEST.MF"
main = b"Manifest-Version: 1.0\r\nMain-Class: selection.ManifestSelectionProbe"
def create(path, entries):
    with ZipFile(path, "w") as jar:
        for name, content in entries:
            jar.writestr(name, content)
        for file in Path("selection").glob("*.class"):
            jar.write(file)

standard = canonical, main + b"\r\n\r\nName: selection/\r\nImplementation-Title: stan\r\n dard\r\n"
other = canonical.lower(), main + b"$Alternative\n\nName: selection/\nImplementation-Title: alternative\n"
create("app.jar", [standard, other])
create("data/reverse.jar", [other, standard])
create("data/aliases.jar", [(canonical.title(), standard[1]), other])
with warnings.catch_warnings():
    warnings.filterwarnings("ignore", message="Duplicate name:")
    create("data/repeated.jar", [standard, other, standard])
create("data/cr.jar", [(canonical, main + b"\r")])
create("unterminated.jar", [(canonical, main)])
for label, malformed in [("field", b"Bad Header: value"), ("section", b"\nBad: value"),
                         ("long", b"Title: " + b"a"*510)]:
    create(label + ".jar", [(canonical, main + b"\n" + malformed + b"\n")])
PY
"$java" -jar app.jar data/*.jar >expected
"$cli" wasm --java-version "$release" app.jar -o app.wasm
mv app.jar hidden
"$cli" run --allow-dir "$work/data::/data" app.wasm -- /data/aliases.jar /data/cr.jar /data/repeated.jar /data/reverse.jar >actual
diff -u expected actual
for jar in field.jar section.jar long.jar unterminated.jar; do
    if "$java" -jar "$jar" >ref.log 2>&1; then echo "OpenJDK accepted $jar"; exit 1; fi
    if "$cli" wasm --java-version "$release" "$jar" -o invalid.wasm >actual.log 2>&1; then
        echo "unjw accepted $jar"; exit 1
    fi
    if [[ $jar != unterminated.jar ]]; then grep -q 'invalid JAR manifest' actual.log || { cat actual.log; exit 1; }; fi
done
echo "PASS manifest selection and parsing (Java $release)"
