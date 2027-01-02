#!/usr/bin/env bash
# Compare the public cause and suppression APIs in actual and virtual class resources.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/ClassBytes.java" <<'JAVA'
import java.io.InputStream;

public class ClassBytes {
    public static void main(String[] args) throws Exception {
        try (InputStream in = ClassLoader.getSystemResourceAsStream(args[0] + ".class")) {
            byte[] block = new byte[8192];
            int count;
            while ((count = in.read(block)) != -1) System.out.write(block, 0, count);
        }
    }
}
JAVA
javac --release 8 -Xlint:-options -d "$work" "$work/ClassBytes.java"
jar cfe "$work/app.jar" ClassBytes -C "$work" ClassBytes.class
"$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
owners=(java/lang/{Throwable,ExceptionInInitializerError,ClassNotFoundException}
        java/lang/reflect/{InvocationTargetException,UndeclaredThrowableException}
        java/security/PrivilegedActionException java/io/UncheckedIOException)
mkdir "$work/ref" "$work/actual"
for owner in "${owners[@]}"; do
    "$java" -jar "$work/app.jar" "$owner" >"$work/ref/${owner##*/}.class"
    "$cli" run "$work/app.wasm" -- "$owner" >"$work/actual/${owner##*/}.class"
done
for side in ref actual; do
    javap -public "$work/$side"/*.class | awk '
        /public .*class / {owner=$3}
        / (getCause|addSuppressed|getSuppressed|initCause)\(/ {print owner, $0}
    ' | LC_ALL=C sort >"$work/$side.txt"
done
test -s "$work/ref.txt"
diff -u "$work/ref.txt" "$work/actual.txt"
echo "PASS virtual Throwable declarations (Java $release)"
