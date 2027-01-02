#!/usr/bin/env bash
# Compare the first and subsequent resolutions of method reference targets.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/Target.java" <<'JAVA'
public class Target {
    public static String removed() { return "removed"; }
    public static String changed() { return "changed"; }
    public String instance() { return "instance"; }
    public static String hidden() { return "hidden"; }
}
class OptionalTarget {
    static String value() { return "optional"; }
}
JAVA
javac -source 8 -target 8 -Xlint:-options -d "$work/classes" \
    tests/fixtures/LambdaLinkageProbe.java "$work/Target.java"
mv "$work/classes/OptionalTarget.class" "$work/"
cat >"$work/Target.java" <<'JAVA'
public class Target {
    static { System.out.println("unexpected initialization"); }
    public Target(int x) {}
    public String changed() { return "changed"; }
    public static String instance() { return "instance"; }
    private static String hidden() { return "hidden"; }
}
JAVA
javac --release 8 -Xlint:-options -d "$work/classes" "$work/Target.java"
jar cfe "$work/app.jar" LambdaLinkageProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/reference"
test "$(grep -cx 'created lambda' "$work/reference")" == 2
if grep -q 'unexpected initialization' "$work/reference"; then exit 1; fi
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/removed.jar"
"$cli" run "$work/app.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS LambdaLinkageProbe (Java $version)"
