#!/usr/bin/env bash
# A new object and the original Java throw site must survive constructor sharing.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
ref=${UNJW_REFERENCE_JAVA:-java}
version=$("$ref" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
mkdir "$work/classes"
{
    cat <<'JAVA'
public class NullSites {
    static Object receiver;
    static NullPointerException previous;
    static String call(int i) {
        switch (i) {
JAVA
    for ((i=0; i<128; i++)); do
        echo "            case $i: return receiver.toString();"
    done
    cat <<'JAVA'
            default: throw new AssertionError();
        }
    }
    public static void main(String[] args) {
        for (int i = 0; i < 256; i++) {
            try {
                call(i % 128);
                throw new AssertionError();
            } catch (NullPointerException failure) {
                if (failure == previous) throw new AssertionError();
                previous = failure;
                System.out.println(failure.getMessage());
                StackTraceElement[] trace = failure.getStackTrace();
                System.out.println(trace.length);
                for (StackTraceElement site : trace)
                    System.out.println(site.getMethodName() + ":" + site.getLineNumber());
            }
        }
        receiver = "ok";
        System.out.println(call(127));
    }
}
JAVA
} >"$work/NullSites.java"
javac --release 8 -Xlint:-options -g -d "$work/classes" "$work/NullSites.java"
jar cfe "$work/app.jar" NullSites -C "$work/classes" .
"$ref" -jar "$work/app.jar" >"$work/expected"
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
"$cli" run "$work/app.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS NullSites (Java $version, $(wc -c <"$work/app.wasm") bytes)"
