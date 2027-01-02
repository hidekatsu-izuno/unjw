#!/usr/bin/env bash
# Compare deployment-time multi-release selection independently of the Java target.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
cat >"$work/Main.java" <<'JAVA'
import java.io.InputStream;
public class Main {
    static int resource(String name) throws Exception {
        try (InputStream in = Main.class.getClassLoader().getResourceAsStream(name)) {
            return in == null ? -1 : in.read();
        }
    }
    public static void main(String[] args) throws Exception {
        System.out.println(System.getProperty("java.specification.version"));
        System.out.println(System.getProperty("jdk.util.jar.version"));
        System.out.println(System.getProperty("jdk.util.jar.enableMultiRelease"));
        System.out.println(Local.choice() + "/" + Dep.choice());
        System.out.println(resource("local.bin") + "/" + resource("dep.bin"));
        System.out.println(resource("META-INF/versions/21/dep.bin"));
        System.out.println(Fallback.choice() + "/" + resource("fallback.bin"));
        System.out.println(resource("META-INF/versions/8/fallback.bin") + "/" + resource("too-old.bin"));
        System.clearProperty("jdk.util.jar.version");
        System.setProperty("jdk.util.jar.enableMultiRelease", "changed");
        System.setProperties(null);
        System.out.println(System.getProperty("jdk.util.jar.version"));
        System.out.println(System.getProperty("jdk.util.jar.enableMultiRelease"));
    }
}
JAVA
for n in 8 9 11 16 17 21 25; do
    for cls in Local Dep Fallback; do
        printf 'public class %s { public static int choice() { return %s; } }\n' "$cls" "$n" >"$work/$cls.java"
    done
    javac --release 8 -Xlint:-options -d "$work/$n" "$work/Local.java" "$work/Dep.java" "$work/Fallback.java"
done
javac --release 8 -Xlint:-options -cp "$work/8" -d "$work" "$work/Main.java"
python3 - "$work" <<'PY'
from pathlib import Path
import sys, zipfile
work = Path(sys.argv[1])
for cls, name in [('Local','app'), ('Dep','dep')]:
    with zipfile.ZipFile(work / (name + '.jar'), 'w') as jar:
        manifest = 'Manifest-Version: 1.0\r\nMulti-Release: true\r\n'
        if name == 'app':
            manifest += 'Main-Class: Main\r\nClass-Path: dep.jar tail.jar\r\n'
            jar.write(work / 'Main.class', 'Main.class')
        jar.writestr('META-INF/MANIFEST.MF', manifest + '\r\n')
        # A runtime view can select versions/8, but the base view must
        # bypass it. Include both an application resource and a dependency class.
        if name == 'app':
            jar.writestr('fallback.bin', b'B')
            jar.writestr('META-INF/versions/8/fallback.bin', b'V')
            jar.writestr('META-INF/versions/7/too-old.bin', b'X')
        else:
            jar.write(work / '8' / 'Fallback.class', 'Fallback.class')
            jar.write(work / '9' / 'Fallback.class', 'META-INF/versions/8/Fallback.class')
        for n in (8, 9, 11, 16, 17, 21, 25):
            prefix = '' if n == 8 else f'META-INF/versions/{n}/'
            jar.write(work / str(n) / (cls+'.class'), prefix + cls+'.class')
            jar.writestr(prefix + cls.lower()+'.bin', bytes([n]))
with zipfile.ZipFile(work / 'tail.jar', 'w') as jar:
    jar.write(work / '8' / 'Dep.class', 'Dep.class')
PY
if (( version > 8 )); then
    if "$cli" wasm --java-version "$version" -Djdk.util.jar.version=invalid "$work/app.jar" >"$work/log" 2>&1; then
        echo "Invalid JAR version accepted" >&2
        exit 1
    fi
    grep -Fq 'invalid jdk.util.jar.version' "$work/log"
fi
if (( $# == 0 )); then set -- 16 7 99 false force １６; fi
for mode in "$@"; do
    case "$mode" in
        false|force) props=("-Djdk.util.jar.enableMultiRelease=$mode" -Djdk.util.jar.version=11);;
        *) props=("-Djdk.util.jar.version=$mode");;
    esac
    "$java" "${props[@]}" -jar "$work/app.jar" >"$work/ref"
    "$cli" run --java-version "$version" "${props[@]}" "$work/app.jar" >"$work/direct"
    diff -u "$work/ref" "$work/direct"
    "$cli" wasm --java-version "$version" "${props[@]}" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/tail.jar" "$work/tail.hidden"
    mv "$work/dep.jar" "$work/dep.hidden"
    mv "$work/app.jar" "$work/app.hidden"
    "$cli" run "$work/app.wasm" >"$work/out"
    diff -u "$work/ref" "$work/out"
    mv "$work/tail.hidden" "$work/tail.jar"
    mv "$work/dep.hidden" "$work/dep.jar"
    mv "$work/app.hidden" "$work/app.jar"
    echo "PASS JarView (Java $version, $mode)"
done
