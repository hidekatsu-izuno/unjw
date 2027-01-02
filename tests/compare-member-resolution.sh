#!/usr/bin/env bash
# Compile against the old API, then deploy the replacement via manifest Class-Path.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/MemberResolutionProbe.java
cd "$work"
cat >Replacement.java <<'JAVA'
package binary;
class Api {
    int first;
    static int second;
    void wasStatic() {}
    static void wasVirtual() {}
}
interface Contract { static void changed() {} }
interface FormerClass {
    static void call() { System.out.println("interface static"); }
    void virtual();
}
class FormerInterface {
    static void call() { System.out.println("class static"); }
    void virtual() {}
}
JAVA
javac --release 8 -Xlint:-options -d replacement Replacement.java
jar cf api.jar -C replacement .
printf 'Main-Class: binary.MemberResolutionProbe\nClass-Path: api.jar\n' >manifest
jar cfm app.jar manifest -C classes binary/MemberResolutionProbe.class -C classes binary/Derived.class
"$java" -jar app.jar >expected
"$cli" wasm --java-version "$version" app.jar -o app.wasm
mv api.jar replaced.jar
"$cli" run app.wasm >actual
diff -u expected actual
echo "PASS MemberResolutionProbe (Java $version)"
