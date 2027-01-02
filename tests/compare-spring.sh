#!/usr/bin/env bash
# Run against unmodified Spring libraries already installed in a Maven repository.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO:-$HOME/.m2/repository}
version=$(javac -version | awk -F '[ .]' '{print $2}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
case ${1:-core} in
    core) name=CoreProbe; modules=(core) ;;
    context) name=ContextProbe; modules=(core beans context expression aop) ;;
    injection) name=InjectionProbe; modules=(core beans context expression aop) ;;
    scan) name=ScanProbe; modules=(core beans context expression aop) ;;
    nested-scan) name=NestedScanProbe; modules=(core beans context expression aop) ;;
    *) echo "usage: bash tests/compare-spring.sh [core|context|injection|scan|nested-scan] [--measure|--measure-wasm]" >&2; exit 2 ;;
esac
root="$work/root"
lib="$root/BOOT-INF/lib"
classes="$root/BOOT-INF/classes"
mkdir -p "$lib" "$classes"
tools="$repo/org/springframework/boot/spring-boot-loader-tools/4.2.0/spring-boot-loader-tools-4.2.0.jar"
unzip -p "$tools" META-INF/loader/spring-boot-loader.jar >"$work/loader.jar"
(cd "$root" && jar xf "$work/loader.jar")
for module in "${modules[@]}"; do
    cp "$repo/org/springframework/spring-$module/7.1.0/spring-$module-7.1.0.jar" "$lib/"
done
cp "$repo/commons-logging/commons-logging/1.4.0/commons-logging-1.4.0.jar" "$lib/"
if [[ $name != CoreProbe ]]; then
    for module in commons observation; do
        cp "$repo/io/micrometer/micrometer-$module/1.18.0/micrometer-$module-1.18.0.jar" "$lib/"
    done
fi
javac --release 17 -cp "$lib/*" -d "$classes" "tests/fixtures/boot/$name.java"
echo 'hello spring' >"$classes/message.txt"
main=$name
if [[ $name == ScanProbe ]]; then main=example.scan.ScanProbe; fi
if [[ $name == NestedScanProbe ]]; then
    main=example.nested.NestedScanProbe
    # Neither implementation appears in the application class files.
    javac --release 17 -cp "$lib/*" -d "$work/destination" tests/fixtures/boot/nested/Destination.java
    echo 'nested spring' >"$work/destination/example/nested/destination.txt"
    jar cf "$lib/destination.jar" -C "$work/destination" .
    javac --release 17 -cp "$lib/*:$classes" -d "$work/greeting" tests/fixtures/boot/nested/LibraryGreeting.java
    jar cf "$lib/greeting.jar" -C "$work/greeting" .
fi
printf 'Main-Class: org.springframework.boot.loader.launch.JarLauncher\nStart-Class: %s\n' "$main" >"$work/manifest"
jar c0fm "$work/app.jar" "$work/manifest" -C "$root" .
java -jar "$work/app.jar" >"$work/reference"
if [[ $name == NestedScanProbe ]]; then
    diff -u - "$work/reference" <<'EXPECTED'
hello nested spring from application
1
true
false
EXPECTED
fi
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
if [[ $name == NestedScanProbe ]]; then
    # Ensure discovery and resource reads use only the compiled deployment.
    mv "$work/app.jar" "$work/original.jar"
    mv "$root" "$work/original"
fi
# Inspect generated code without invoking the much heavier Wasmtime AOT pass.
if [[ ${2:-} == --measure-wasm ]]; then
    python3 - "$work/app.wasm" <<'PYWASM'
import mmap
import sys

def uint(data):
    value = 0
    for shift in range(0, 35, 7):
        byte = data.read_byte()
        value |= (byte & 127) << shift
        if byte < 128:
            return value
    raise ValueError("invalid u32")

with open(sys.argv[1], "rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
    if data.read(8) != b"\0asm\1\0\0\0":
        raise ValueError("expected a core Wasm module")
    while data.tell() < len(data):
        section = data.read_byte()
        size = uint(data)
        if section != 10:
            data.seek(size, 1)
            continue
        end = data.tell() + size
        count = uint(data)
        largest = 0
        for _ in range(count):
            length = uint(data)
            largest = max(largest, length)
            data.seek(length, 1)
        if data.tell() != end:
            raise ValueError("invalid code section")
        print(f"Wasm {len(data)} bytes, {count} functions, largest body {largest} bytes")
        break
    else:
        raise ValueError("missing code section")
PYWASM
    exit 0
fi
if [[ ${2:-} == --measure ]]; then
    mkdir -m 700 "$work/cache"
    stat -c 'Wasm %s bytes' "$work/app.wasm"
    for pass in cold warm1 warm2 warm3; do
        /usr/bin/time -f "$pass %e s %M KiB" "$cli" run --aot-cache-dir "$work/cache" "$work/app.wasm" -- >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        find "$work/cache" -type f -size +0c -printf '%i %T@ %s %p\n' |
            sort >"$work/$pass"
        test -s "$work/$pass"
        if [[ $pass != cold ]]; then diff -u "$work/cold" "$work/$pass"; fi
    done
else
    "$cli" run "$work/app.wasm" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
fi
echo "PASS $name (Java $version)"
