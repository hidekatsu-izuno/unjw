#!/usr/bin/env bash
# Replace dependencies after compilation without editing the caller's bytecode.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/Foreign.java" <<'JAVA'
package external;
public class Foreign { final int local() { return 0; } }
JAVA
javac --release 8 -Xlint:-options -d "$work/classes" "$work/Foreign.java" tests/fixtures/HierarchyChangeProbe.java
cat >"$work/Replacement.java" <<'JAVA'
package hierarchy;
final class Base {}
interface Parent {}
class Face {}
class First {}
class Second extends First {}
class MethodBase {
    protected final String text(String s) { return s; }
    final int local() { return 1; }
    private final int hidden() { return 2; }
    static final int shared() { return 3; }
}
JAVA
javac --release 8 -Xlint:-options -d "$work/changed" "$work/Replacement.java"
cp "$work/changed/hierarchy/"{Base,Parent,Face,Second,MethodBase}.class "$work/classes/hierarchy/"
# Keep the constant pool entry length unchanged. javac rejects notify() in source.
python3 - "$work/classes/hierarchy" <<'PYTHON'
from pathlib import Path
import sys
for name in ("ObjectOverride", "InterfaceOverride"):
    path = Path(sys.argv[1]) / (name + ".class")
    data = path.read_bytes()
    assert data.count(b"notice") == 1
    path.write_bytes(data.replace(b"notice", b"notify"))
PYTHON
types=(FrozenChild ChangedParent ChangedFace First OverridesFinal OverridesLocal Independent
       ObjectOverride InterfaceOverride)
if ((version >= 17)); then
    cat >"$work/Sealed.java" <<'JAVA'
package hierarchy;
sealed class SealedParent permits Accepted {}
final class Accepted extends SealedParent {}
sealed interface SealedFace permits Allowed {}
final class Allowed implements SealedFace {}
JAVA
    javac --release 17 -d "$work/classes" "$work/Sealed.java"
    types+=(Unlisted UnlistedImplementation)
fi
for main in HierarchyChangeProbe FrozenChild First OverridesFinal; do
    jar cfe "$work/app.jar" "hierarchy.$main" -C "$work/classes" .
    expected=0
    actual=0
    "$java" -jar "$work/app.jar" "${types[@]}" >"$work/jdk.out" 2>"$work/jdk.err" || expected=$?
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" -- "${types[@]}" >"$work/wc.out" 2>"$work/wc.err" || actual=$?
    diff -u "$work/jdk.out" "$work/wc.out"
    diff -u "$work/jdk.err" "$work/wc.err"
    [[ $expected == "$actual" ]] || { echo "exit $actual, expected $expected" >&2; exit 1; }
    echo "PASS $main (Java $version)"
done
