#!/usr/bin/env bash
# Load a hierarchy whose superclass or indirect interface belongs to a split package.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp tests/fixtures/PackageHierarchyProbe.java "$work/"
cd "$work"
mkdir -p deployment classes
echo 'package shared; public class Gate {}' >Gate.java
echo 'package shared; public class Parent { static { System.out.println("init Parent"); } }' >Parent.java
cat >Marker.java <<'JAVA'
package shared;
public interface Marker {
    Object VALUE = initialize();
    static Object initialize() {
        System.out.println("init Marker");
        return new Object();
    }
}
JAVA
javac --release 8 -Xlint:-options -d classes Gate.java Parent.java Marker.java PackageHierarchyProbe.java
jar cf deployment/lib.jar -C classes shared/Marker.class -C classes shared/Parent.class
printf 'Class-Path: lib.jar\n\nName: shared/\nSealed: true\n' >manifest
(cd classes && jar cfem ../deployment/app.jar PackageHierarchyProbe ../manifest shared/Gate.class PackageHierarchyProbe*.class)
"$cli" wasm --java-version "$version" deployment/app.jar -o app.wasm
for mode in sealed open; do
    "$java" -jar deployment/app.jar "$mode" >"$mode.expected"
done
mv deployment/lib.jar lib.saved
"$java" -jar deployment/app.jar missing >missing.expected
"$cli" wasm --java-version "$version" deployment/app.jar -o missing.wasm
[[ $(grep -c ' rejected$' sealed.expected) == 13 ]]
if grep -q '^init ' sealed.expected; then
    echo 'Rejected hierarchy ran an initializer on the reference JVM' >&2
    exit 1
fi
[[ $(grep -c '^init ' open.expected) == 6 ]]
[[ $(tail -1 open.expected) == 'init Marker' ]]
mv deployment saved
"$cli" run missing.wasm -- missing >actual
diff -u missing.expected actual
echo "PASS PackageHierarchyProbe (missing, Java $version)"
for mode in sealed open; do
    "$cli" run app.wasm -- "$mode" >actual
    diff -u "$mode.expected" actual
    echo "PASS PackageHierarchyProbe ($mode, Java $version)"
done
