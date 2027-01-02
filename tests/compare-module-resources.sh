#!/usr/bin/env bash
# Compare lookup aliases and package access using two named JARs.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/src/app/test" "$work/src/lib/api"
echo 'module app { requires lib; }' >"$work/src/app/module-info.java"
echo 'module lib { exports api; opens shared to app; opens opened; }' >"$work/src/lib/module-info.java"
for pkg in secret shared opened; do
    mkdir -p "$work/src/lib/$pkg"
    echo "package $pkg; public class Marker {}" >"$work/src/lib/$pkg/Marker.java"
done
cat >"$work/src/lib/api/Access.java" <<'JAVA'
package api;
public class Access {
    public static int own(String name) throws Exception {
        return read(Access.class.getModule().getResourceAsStream(name));
    }

    public static int read(java.io.InputStream stream) throws Exception {
        if (stream == null) return -2;
        try (stream) { return stream.read(); }
    }
}
JAVA
cp tests/fixtures/ModuleDirectoryProbe.java "$work/src/app/test/"
javac --release 11 --module-source-path "$work/src" -d "$work/classes" -m app,lib
for pkg in secret api shared opened; do
    mkdir -p "$work/classes/lib/$pkg/sub"
    echo "$pkg" >"$work/classes/lib/$pkg/data.txt"
    echo nested >"$work/classes/lib/$pkg/sub/more.txt"
done
for multi_release in false true; do
    printf 'Multi-Release: %s\n' "$multi_release" >"$work/manifest"
    jar cfm "$work/lib.jar" "$work/manifest" -C "$work/classes/lib" .
    jar cfe "$work/app.jar" test.ModuleDirectoryProbe -C "$work/classes/app" .
    python3 - "$work/lib.jar" <<'PY'
import sys
import zipfile
with zipfile.ZipFile(sys.argv[1], "a") as archive:
    archive.writestr("collision/", b"")
    archive.writestr("collision", b"exact")
    archive.writestr("implicit/item", b"no directory entry")
    for release in (11, 17, 21, 25, 26):
        archive.writestr(f"META-INF/versions/{release}/opened/data.txt", bytes([release]))
    archive.writestr("META-INF/versions/11/secret/data.txt", b"private")
    archive.writestr("META-INF/versions/11/opened/Marker.class", archive.read("opened/Marker.class"))
    archive.writestr("META-INF/versions/11/only.txt", b"only")
    archive.writestr("META-INF/versions/11/dir/", b"")
PY
    "$java" --module-path "$work/lib.jar:$work/app.jar" -m app >"$work/reference"
    "$cli" wasm --java-version "$version" --module-path "$work/lib.jar" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/lib.jar" "$work/lib.hidden"
    mv "$work/app.jar" "$work/app.hidden"
    "$cli" run "$work/app.wasm" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS ModuleDirectoryProbe (Java $version, multi-release=$multi_release)"
done
