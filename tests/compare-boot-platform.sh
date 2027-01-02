#!/usr/bin/env bash
# Resolve platform properties before linking, then reuse the archive without its JAR.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
settings=$("$java" -XshowSettings:properties -version 2>&1)
version=$(awk '/java.specification.version =/ {print $3}' <<<"$settings")
arch=$(awk '/os.arch =/ {print $3}' <<<"$settings")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/root/BOOT-INF/classes"
javac --release 17 -d "$work/root/BOOT-INF/classes" tests/fixtures/boot/PropertiesProbe.java
cd "$work"
(cd root && jar xf "$loader")
cat >manifest <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: PropertiesProbe
Loader-Config-Name: platform-${os.arch}
MANIFEST
cat >"root/BOOT-INF/classes/platform-$arch.properties" <<'PROPERTIES'
loader.main=PropertiesProbe$Override
loader.args=${os.name} ${os.arch} ${os.version} ${java.io.tmpdir} ${java.specification.name} ${java.specification.vendor} ${sun.arch.data.model}
PROPERTIES
jar c0fm app.jar manifest -C root .
"$java" -jar app.jar tail >expected
grep -Fxq override expected
"$cli" run --java-version "$version" app.jar -- tail >actual
diff -u expected actual
"$cli" wasm --java-version "$version" app.jar -o app.wasm
mv app.jar reference.jar
"$cli" run app.wasm -- tail >actual
diff -u expected actual
echo "PASS PropertiesLauncher platform configuration (Java $version)"
args='environment ${os.arch} ${java.io.tmpdir} ${unjw.label:default}'
LOADER_ARGS="$args" UNJW_LABEL=inherited "$java" -jar reference.jar tail >expected
LOADER_ARGS="$args" UNJW_LABEL=inherited "$cli" run app.wasm -- tail >actual
diff -u expected actual
LOADER_ARGS="$args" "$java" "-Djava.io.tmpdir=$work" -jar reference.jar tail >expected
LOADER_ARGS="$args" UNJW_LABEL=hidden "$cli" run --allow-env LOADER_ARGS "-Djava.io.tmpdir=$work" app.wasm -- tail >actual
diff -u expected actual
"$java" -jar reference.jar tail >expected
LOADER_ARGS=hidden "$cli" run --allow-env "" app.wasm -- tail >actual
diff -u expected actual
echo "PASS PropertiesLauncher inherited and restricted environment (Java $version)"
