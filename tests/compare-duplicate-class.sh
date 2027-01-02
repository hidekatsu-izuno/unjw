#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp tests/fixtures/DuplicateClassProbe.java "$work/"
cd "$work"
for choice in 17 83; do
    echo "public class Choice { public static int value() { return $choice; } }" > Choice.java
    javac --release 8 -Xlint:-options -d "$choice" Choice.java
done
javac --release 8 -Xlint:-options -cp 83 DuplicateClassProbe.java
python3 - <<'PY'
from zipfile import ZipFile, ZIP_DEFLATED, ZIP_STORED
import warnings
warnings.filterwarnings("ignore", message="Duplicate name:")
def members(z):
    for choice, method in [(17, ZIP_DEFLATED), (83, ZIP_STORED)]:
        z.write(str(choice) + "/Choice.class", "Choice.class", method)
        z.writestr("marker", bytes([choice]), method)
with ZipFile("lib.jar", "w") as lib:
    members(lib)
for where in ["root", "external"]:
    with ZipFile(where + ".jar", "w") as app:
        cp = "" if where == "root" else "Class-Path: lib.jar\n"
        app.writestr("META-INF/MANIFEST.MF", "Manifest-Version: 1.0\nMain-Class: DuplicateClassProbe\n" + cp + "\n")
        # Cross the root ZIP spill threshold before writing any classes.
        with app.open("bulk.bin", "w") as out:
            for i in range(20):
                out.write(bytes([i]) * (256 * 1024))
            out.write(b"tail")
        app.write("DuplicateClassProbe.class")
        if where == "root": members(app)
PY
cases=(external root)
flags=()
if [[ ${1:-} == --signed ]]; then
    cases=(external)
    flags=(signed)
    keytool -genkeypair -alias test -keyalg RSA -dname CN=DuplicateClassProbe \
        -keystore test.p12 -storepass changeit -validity 1 >/dev/null
    jar cf signed.jar -C 83 Choice.class
    jarsigner -keystore test.p12 -storepass changeit signed.jar test >/dev/null
    jarsigner -keystore test.p12 -storepass changeit external.jar test >/dev/null
    python3 - <<'PY'
from zipfile import ZipFile, ZIP_DEFLATED, ZIP_STORED
import warnings
warnings.filterwarnings("ignore", message="Duplicate name:")
with ZipFile("signed.jar") as signed:
    for path, earlier in [("lib.jar", 83), ("invalid.jar", 17)]:
        with ZipFile(path, "w") as target:
            for entry in signed.infolist():
                if entry.filename == "Choice.class":
                    target.write(str(earlier) + "/Choice.class", "Choice.class", ZIP_DEFLATED)
                target.writestr(entry.filename, signed.read(entry), ZIP_STORED)
PY
fi
for where in "${cases[@]}"; do
    "$java" -jar "$where.jar" original "${flags[@]}" > expected
    "$cli" wasm --java-version "$version" "$where.jar" -o app.wasm
    mv "$where.jar" hidden
    mv lib.jar removed
    "$cli" run app.wasm -- virtual "${flags[@]}" > actual
    diff -u expected actual
    mv removed lib.jar
    echo "PASS DuplicateClassProbe ($where Java $version)"
done
if [[ ${1:-} == --signed ]]; then
    # The selected copy is still valid. The earlier class must not become
    # an executable binding if its original bytes fail signature verification.
    mv hidden external.jar
    mv invalid.jar lib.jar
    if "$cli" wasm --java-version "$version" external.jar -o invalid.wasm > error.log 2>&1; then
        echo "Accepted an invalid shadowed class" >&2
        exit 1
    fi
    grep -q "JAR signature verification failed for Choice.class" error.log || { cat error.log; exit 1; }
    echo "PASS rejected invalid shadowed class (Java $version)"
fi
