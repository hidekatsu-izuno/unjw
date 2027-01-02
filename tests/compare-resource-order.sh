#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
loader=$(realpath "${1:?supply spring-boot-loader.jar}")
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for value in 1 2 3; do
    echo "public class Shadow { public static int value() { return $value; } }" >"$work/Shadow.java"
    javac --release 17 -d "$work/$value" "$work/Shadow.java"
done
javac --release 17 -cp "$work/1" -d "$work/classes" tests/fixtures/boot/ResourceOrderProbe.java
cd "$work"
printf C >classes/marker.txt
mkdir -p root/BOOT-INF/lib
(cd root && jar xf "$loader")
cp -r classes root/BOOT-INF/classes
printf R >root/marker.txt
python3 - <<'PY'
from zipfile import ZipFile, ZIP_DEFLATED
import warnings
warnings.filterwarnings('ignore', message='Duplicate name:')
for name in ['z', 'a']:
    with ZipFile('root/BOOT-INF/lib/' + name + '.jar', 'w') as z:
        z.writestr('marker.txt', name)
        z.writestr('folder/', '')
        z.writestr('folder/file.txt', name)
        z.writestr('shared.txt', name.upper(), ZIP_DEFLATED)
        z.writestr('shared.txt', name)
        if name == 'z':
            z.writestr('only.txt', '!')
# Repeat a class with the same relative hash order as the resources in a.jar.
with ZipFile('root/BOOT-INF/lib/code.jar', 'w') as z:
    z.writestr('marker.txt', 'c')
    z.writestr('folder/', '')
    z.writestr('folder/file.txt', 'c')
    z.write('1/Shadow.class', 'Shadow.class', ZIP_DEFLATED)
    z.write('2/Shadow.class', 'Shadow.class')
PY
printf 'Class-Path: root/BOOT-INF/lib/z.jar root/BOOT-INF/lib/a.jar root/BOOT-INF/lib/code.jar root/BOOT-INF/lib/z.jar\n' >plain.mf
jar cfme plain.jar plain.mf ResourceOrderProbe -C classes .
printf 'Main-Class: org.springframework.boot.loader.launch.JarLauncher\nStart-Class: ResourceOrderProbe\n' >boot.mf
jar c0fm boot.jar boot.mf -C root org -C root marker.txt -C root BOOT-INF/classes -C root BOOT-INF/lib/z.jar -C root BOOT-INF/lib/a.jar -C root BOOT-INF/lib/code.jar
# Keep the libraries in central-directory order, with a provided dependency
# between regular ones. Only the executable WarLauncher includes that entry.
mkdir -p root/WEB-INF/{lib,lib-provided}
cp -r classes root/WEB-INF/classes
cp root/BOOT-INF/lib/{z,a,code}.jar root/WEB-INF/lib
mkdir provided
printf P >provided/marker.txt
jar cf root/WEB-INF/lib-provided/p.jar -C provided . -C 3 Shadow.class
members=(-C root WEB-INF/classes -C root WEB-INF/lib/z.jar -C root WEB-INF/lib-provided/p.jar
         -C root WEB-INF/lib/a.jar -C root WEB-INF/lib/code.jar)
jar c0fe web.war ResourceOrderProbe -C root marker.txt "${members[@]}"
printf 'Main-Class: org.springframework.boot.loader.launch.WarLauncher\nStart-Class: ResourceOrderProbe\n' >war.mf
jar c0fm bootweb.war war.mf -C root org -C root marker.txt "${members[@]}"
for archive in boot.jar plain.jar web.war bootweb.war; do
    kind=${archive%.*}
    options=()
    if [[ $archive == *.war ]]; then options+=(--command); fi
    if [[ $kind == web ]]; then
        "$java" -cp root/WEB-INF/classes:root/WEB-INF/lib/z.jar:root/WEB-INF/lib/a.jar:root/WEB-INF/lib/code.jar ResourceOrderProbe >expected
    else
        "$java" -jar "$archive" >expected
    fi
    grep -qx "count=2" expected
    case "$kind" in
        bootweb) grep -qx "class=3" expected ;;
        boot) grep -qx "class=1" expected ;;
        *) grep -qx "class=2" expected ;;
    esac
    # R = launcher root, C = application classes, P = provided dependency.
    markers=$(awk -F= '/^count=/{exit} /^entry=/{printf "%c", $2}' expected)
    case "$kind" in
        boot) order=RCzac ;;
        bootweb) order=RCzPac ;;
        *) order=Czac ;;
    esac
    if [[ $markers != "$order" ]]; then
        echo "$kind reference marker order was $markers, expected $order" >&2
        exit 1
    fi
    "$cli" wasm "${options[@]}" --java-version "$version" "$archive" -o "$kind.wasm"
    mv "$archive" "$kind.hidden"
    mv root hidden
    mkdir "$kind-run"
    mv "$kind.wasm" "$kind-run/app.wasm"
    (cd "$kind-run" && "$cli" run app.wasm) >actual
    mv hidden root
    diff -u expected actual
    echo "PASS ResourceOrderProbe ($kind, Java $version)"
done
