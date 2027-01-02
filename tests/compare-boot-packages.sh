#!/usr/bin/env bash
# The same package is split across application classes and two libraries.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/root/BOOT-INF/lib" "$work/root/BOOT-INF/classes" "$work/external"
javac --release 17 -d "$work/root/BOOT-INF/classes" tests/fixtures/boot/BootPackageProbe.java
cd "$work"
(cd root && jar xf "$loader")
for name in App Plain Locked Companion; do
    cat >"$name.java" <<JAVA
package sample;
public class $name {
    static { System.out.println("init $name"); }
}
JAVA
done
javac --release 17 -d classes App.java Plain.java Locked.java Companion.java
mkdir -p root/BOOT-INF/classes/sample
cp classes/sample/App.class root/BOOT-INF/classes/sample/
for name in App Plain Locked; do
    cat >"$name.mf" <<MANIFEST
Implementation-Version: $name
Implementation-Vendor: vendor-$name
Specification-Version: 2.1

Name: sample/
Specification-Title: section-$name
MANIFEST
done
echo 'Sealed: true' >>Locked.mf
jar cfm external/plain.jar Plain.mf -C classes sample/Plain.class
jar cfm external/locked.jar Locked.mf -C classes sample/Locked.class -C classes sample/Companion.class
cp external/*.jar root/BOOT-INF/lib/
# Distinguish metadata selected from the nested copy from the class path copy.
sed 's/section-Plain/section-External/' Plain.mf >External.mf
jar cfm external/plain.jar External.mf -C classes sample/Plain.class

compare() {
    local scenario=$1 launcher=$2 extra=$3
    printf 'Main-Class: org.springframework.boot.loader.launch.%s\nStart-Class: BootPackageProbe\n' "$launcher" >manifest
    if [[ -n $extra ]]; then echo "$extra" >>manifest; fi
    cat App.mf >>manifest
    jar c0fm app.jar manifest -C root .
    "$cli" wasm --java-version "$version" app.jar -o app.wasm
    for order in 'App Plain Locked Companion' 'Plain App Locked' 'Locked Companion App Plain'; do
        read -ra args <<<"$order"
        "$reference" -jar app.jar "${args[@]}" >expected
        "$cli" run app.wasm -- "${args[@]}" >actual
        diff -u expected actual
        echo "PASS BootPackageProbe ($scenario, Java $version, $order)"
    done
}
compare nested JarLauncher ''
compare parent JarLauncher 'Class-Path: external/plain.jar external/locked.jar'
compare external PropertiesLauncher 'Loader-Path: external/locked.jar'
compare mixed PropertiesLauncher 'Loader-Path: external/plain.jar'
mv root/BOOT-INF/lib/locked.jar saved.jar
compare file-only PropertiesLauncher 'Loader-Path: external/locked.jar'
mv saved.jar root/BOOT-INF/lib/locked.jar
mv root/BOOT-INF root/WEB-INF
compare war WarLauncher ''
