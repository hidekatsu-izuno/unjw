#!/usr/bin/env bash
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root="$work/root"
home="$work/home"
classes="$home/loose classes"
mkdir -p "$root/BOOT-INF/classes" "$root/extras" "$classes" "$home/日本+lib" "$work/lib"
(cd "$root" && jar xf "$loader")
printf 'public class Source { public static String value() { return "library"; } }\n' >"$work/Source.java"
javac --release 17 -d "$work/lib" "$work/Source.java"
javac --release 17 -cp "$work/lib" -d "$classes" tests/fixtures/boot/PropertiesPathProbe.java
echo L >"$work/lib/choice.txt"
echo C >"$classes/choice.txt"
echo E >"$root/extras/choice.txt"
echo A >"$root/BOOT-INF/classes/choice.txt"
jar cf "$home/日本+lib/test, lib.jar" -C "$work/lib" .
cat >"$work/manifest" <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: PropertiesPathProbe
MANIFEST
lib='%E6%97%A5%E6%9C%AC%2Blib/test%2C%20lib.jar'
printf 'loader.path=file:loose+classes,file:%s,file:extras\n' "$lib" >"$home/loader.properties"
printf 'loader.path=file:%s,file:extras,file:loose%%20classes\n' "$lib" >"$work/settings +.properties"
jar c0fm "$work/app.jar" "$work/manifest" -C "$root" .
compare() {
    local scenario=$1
    shift
    (cd "$work" && "$reference" "-Dloader.home=$home" "$@" -jar app.jar) >"$work/reference"
    "$cli" run --java-version "$version" "-Dloader.home=$home" "$@" "$work/app.jar" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS PropertiesLauncher file URL $scenario (Java $version)"
}
compare relative
compare literal "-Dloader.path=file:$lib,loose classes,extras"
compare absolute "-Dloader.path=file://$home/$lib,file:$home/loose%20classes,file:extras,file:$home/$lib"
compare config "-Dloader.config.location=file://$work/settings+%2B.properties"
(cd "$home" && "$reference" -jar ../app.jar >../expected &&
    "$cli" wasm --java-version "$version" ../app.jar -o ../app.wasm)
# Archive-provided paths are checked after decoding. A parent directory
# outside loader.home must not become a dependency via an escaped path.
mkdir "$work/outside"
cp "$work/lib/Source.class" "$work/outside/"
printf 'loader.path=file:%%2e%%2e/outside/\n' >"$root/loader.properties"
cat >"$work/Check.java" <<'JAVA'
public class Check {
    public static void main(String[] args) throws Exception {
        try {
            Class.forName("Source");
            throw new AssertionError("Unexpected external path outside launcher home");
        } catch (ClassNotFoundException expected) {}
    }
}
JAVA
javac --release 17 -d "$root/BOOT-INF/classes" "$work/Check.java"
sed -i 's/Start-Class: PropertiesPathProbe/Start-Class: Check/' "$work/manifest"
jar c0fm "$work/restricted.jar" "$work/manifest" -C "$root" .
mkdir "$work/isolated"
(cd "$work/isolated" && "$cli" run --java-version "$version" ../restricted.jar)
mv "$home" "$work/moved"
mv "$work/app.jar" "$work/moved/"
"$cli" run "$work/app.wasm" >"$work/result"
diff -u "$work/expected" "$work/result"
echo "PASS PropertiesLauncher standalone file URL dependencies (Java $version)"
