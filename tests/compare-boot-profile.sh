#!/usr/bin/env bash
# Select a release-specific configuration before linking the Boot application.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/BOOT-INF/classes"
javac --release 17 -d "$work/BOOT-INF/classes" tests/fixtures/boot/PropertiesProbe.java
cd "$work"
jar xf "$loader"
cat >manifest <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: PropertiesProbe
Loader-Config-Name: profile-${java.specification.version}
MANIFEST
cat >"BOOT-INF/classes/profile-$version.properties" <<'PROPERTIES'
loader.main=PropertiesProbe$Override
loader.args=profile ${java.specification.version} ${java.class.version} ${file.separator} ${path.separator} ${java.vm.specification.version}
loader.system=true
unjw.probe=class-${java.class.version}
PROPERTIES
jar c0fm app.jar manifest org META-INF BOOT-INF
"$java" -jar app.jar tail >expected
grep -Fxq override expected
grep -Fxq "initial class-$((version + 44)).0" expected
"$cli" run --java-version "$version" app.jar -- tail >actual
diff -u expected actual
echo "PASS PropertiesLauncher profile selection (Java $version)"
args='-Dloader.args=runtime ${java.specification.version} ${java.class.version} ${unjw.label}'
"$java" -Dloader.system=false "$args" -Dunjw.label=custom -jar app.jar tail >override
"$cli" wasm --java-version "$version" app.jar -o app.wasm
mv app.jar original.jar
mv BOOT-INF original-config
"$cli" run app.wasm -- tail >actual
diff -u expected actual
"$cli" run -Dloader.system=false "$args" -Dunjw.label=custom app.wasm -- tail >actual
diff -u override actual
echo "PASS PropertiesLauncher compiled profile and overrides (Java $version)"
