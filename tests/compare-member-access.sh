#!/usr/bin/env bash
# Link an unchanged caller to a narrower API and compare field write rules by classfile version.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp tests/fixtures/MemberAccessProbe.java "$work"
cd "$work"
cat >Api.java <<'JAVA'
package lib;
public class Api {
    public Api() {}
    private Api(int n) {}
    private static int hidden;
    int local;
    protected static String[] parse(int n, String[][] values) { return null; }
    private int secret() { return 11; }
    protected int allowed() { return 12; }
    public static final int total = 13;
    public final int index = 14;
}
JAVA
mkdir original
sed -e 's/private/public/g' -e 's/protected/public/g' -e 's/    int local/    public int local/' \
    -e 's/final //g' Api.java >original/Api.java
cat >LegacyWrites.java <<'JAVA'
package app;
class LegacyWrites {
    public static int shared;
    public int own;
    static void run() {
        LegacyWrites value = new LegacyWrites();
        try { shared = 42; } catch (IllegalAccessError e) { System.out.println(e); }
        try { value.own = 43; } catch (IllegalAccessError e) { System.out.println(e); }
        System.out.println(shared + ":" + value.own);
    }
}
JAVA
sed 's/LegacyWrites/ModernWrites/g' LegacyWrites.java >ModernWrites.java
javac --release 8 -Xlint:-options -d classes original/Api.java *Writes.java MemberAccessProbe.java
javac --release 8 -Xlint:-options -d classes Api.java
if ((version >= 11)); then
    javac --release 11 -d classes ModernWrites.java
fi
# Add ACC_FINAL to the two fields after javac has emitted their assignments.
python3 - <<'PYTHON'
from pathlib import Path
import re
for path in Path("classes/app").glob("*Writes.class"):
    data = bytearray(path.read_bytes())
    # fields_count, public static field, public field, both without attributes.
    record, = re.finditer(rb"\x00\x02\x00\x09....\x00\x00\x00\x01....\x00\x00", data, re.S)
    for offset in (3, 11):
        data[record.start() + offset] |= 0x10
    path.write_bytes(data)
PYTHON
jar cfe app.jar app.MemberAccessProbe -C classes .
"$java" -jar app.jar >expected
"$cli" wasm --java-version "$version" app.jar -o app.wasm
"$cli" run app.wasm >actual
diff -u expected actual
echo "PASS MemberAccessProbe (Java $version)"
if ((version >= 11)); then
    echo 'module lib.api { exports lib; }' >module-info.java
    javac --release 11 -d classes module-info.java
    jar cf lib.jar -C classes lib -C classes module-info.class
    echo 'module app.main { requires lib.api; }' >module-info.java
    javac --release 11 --module-path lib.jar -d app module-info.java
    jar cfe main.jar app.MemberAccessProbe -C classes app -C app module-info.class
    "$java" --module-path main.jar:lib.jar -m app.main >expected
    "$cli" wasm --java-version "$version" --module-path lib.jar main.jar -o main.wasm
    "$cli" run main.wasm >actual
    diff -u expected actual
    echo "PASS MemberAccessProbe (named modules, Java $version)"
fi
