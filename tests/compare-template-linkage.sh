#!/usr/bin/env bash
# Run through tools/low-load with a JDK 21 reference.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=target/debug/unjw
java=${UNJW_REFERENCE_JAVA:-java}
javac=${UNJW_REFERENCE_JAVAC:-$(dirname "$(command -v "$java")")/javac}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# A custom Processor is legal, but a direct implementation of the sealed
# Linkage interface is rejected before a Java 21 class file can be emitted.
cat > "$work/CustomLinkage.java" <<'JAVA'
abstract class CustomLinkage implements StringTemplate.Processor.Linkage {}
JAVA
if "$javac" -XDrawDiagnostics --enable-preview --release 21 -d "$work" \
        "$work/CustomLinkage.java" > "$work/diagnostic" 2>&1; then
    echo "Unexpectedly compiled custom Processor.Linkage" >&2
    exit 1
fi
grep -F 'compiler.err.cant.inherit.from.sealed' "$work/diagnostic" || {
    cat "$work/diagnostic" >&2
    exit 1
}
echo "PASS sealed Processor.Linkage (Java 21)"
# Check linkage of an existing binary compiled against an unsealed interface.
cat > "$work/SealedLinkageProbe.java" <<'JAVA'
interface Placeholder {}
abstract class LinkageCandidate implements Placeholder {}
public class SealedLinkageProbe {
    public static void main(String[] args) throws Exception {
        try {
            Class.forName("LinkageCandidate");
            throw new AssertionError("accepted custom Linkage");
        } catch (IncompatibleClassChangeError expected) {
            System.out.println(expected.getClass());
        }
    }
}
JAVA
for probe in SealedLinkageProbe FormatHandleProbe TemplateLinkageProbe; do
    if [[ $probe == SealedLinkageProbe ]]; then
        "$javac" --enable-preview --release 21 -d "$work/$probe" "$work/$probe.java"
        python3 - "$work/$probe/LinkageCandidate.class" <<'PY'
from pathlib import Path
import sys

def utf8(name):
    return len(name).to_bytes(2, "big") + name

path = Path(sys.argv[1])
data = path.read_bytes()
old = utf8(b"Placeholder")
assert data.count(old) == 1
path.write_bytes(data.replace(old, utf8(b"java/lang/StringTemplate$Processor$Linkage")))
PY
    else
        "$javac" --enable-preview --release 21 -d "$work/$probe" "tests/fixtures/$probe.java"
    fi
    jar cfe "$work/probe.jar" "$probe" -C "$work/$probe" .
    "$java" --enable-preview -jar "$work/probe.jar" >"$work/reference"
    "$cli" wasm --java-version 21 --enable-preview "$work/probe.jar" -o "$work/probe.wasm"
    "$cli" run "$work/probe.wasm" >"$work/wasm"
    diff -u "$work/reference" "$work/wasm"
    "$cli" run --java-version 21 --enable-preview "$work/probe.jar" >"$work/archive"
    diff -u "$work/reference" "$work/archive"
    echo "PASS $probe (Java 21)"
done
"$java" --enable-preview -jar "$work/probe.jar" bench | cut -d' ' -f1,2 >"$work/expected"
"$cli" run "$work/probe.wasm" -- bench | cut -d' ' -f1,2 >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS repeated template results (Java 21)"
