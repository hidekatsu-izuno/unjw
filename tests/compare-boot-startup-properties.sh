#!/usr/bin/env bash
# Only explicit launcher properties should survive System.setProperties(null).
set -euo pipefail
loader=$(realpath "${1:?supply spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/root/BOOT-INF/classes"
javac --release 17 -d "$work/root/BOOT-INF/classes" tests/fixtures/boot/StartupPropertiesProbe.java
cd "$work"
(cd root && jar xf "$loader")
cat >manifest <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: Unselected
MANIFEST
jar c0fm app.jar manifest -C root .
mkdir -p home/plugins
cat >home/test.properties <<'PROPERTIES'
loader.system=true
loader.args=${loader.home} ${loader.config.name} ${loader.path} ${loader.main} ${region:west}
probe.setting=${loader.config.name}:${region:west}
PROPERTIES
launch=(-Dloader.home=home -Dloader.config.name=test -Dloader.path=plugins -Dloader.main=StartupPropertiesProbe)
"$java" "${launch[@]}" -jar app.jar tail >ref
"$cli" run --java-version "$version" "${launch[@]}" app.jar -- tail >out
diff -u ref out
echo "PASS direct startup properties (Java $version)"
"$cli" wasm --java-version "$version" "${launch[@]}" app.jar -o app.wasm
"$java" "${launch[@]}" -Dregion=east -jar app.jar tail >other
# Explicit runtime properties override the compiled defaults. When publishing
# is enabled, the file replaces loader.args only until the next reset.
defaults=('-Dloader.args=compiled ${region:west}' -Dloader.system=false)
runtime=('-Dloader.args=runtime ${region:west}' -Dloader.system=true -Dregion=north)
"$java" "${launch[@]}" "${defaults[@]}" -jar app.jar tail >defaults
"$java" "${launch[@]}" "${defaults[@]}" "${runtime[@]}" -jar app.jar tail >runtime
"$cli" wasm --java-version "$version" "${launch[@]}" "${defaults[@]}" app.jar -o defaults.wasm
mv home hidden
mv app.jar hidden/
"$cli" run app.wasm -- tail >out
diff -u ref out
"$cli" run -Dregion=east app.wasm -- tail >out
diff -u other out
echo "PASS compiled startup properties (Java $version)"
"$cli" run defaults.wasm -- tail >out
diff -u defaults out
"$cli" run "${runtime[@]}" defaults.wasm -- tail >out
diff -u runtime out
echo "PASS Boot startup defaults and runtime overrides (Java $version)"
