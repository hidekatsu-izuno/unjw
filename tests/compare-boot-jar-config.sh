#!/usr/bin/env bash
# An external configuration archive is an input to compilation only.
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
javac --release 17 -d "$work/root/BOOT-INF/classes" tests/fixtures/boot/PropertiesProbe.java
cd "$work"
(cd root && jar xf "$loader")
cat >manifest <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: PropertiesProbe
Loader-Args: fallback
MANIFEST
jar c0fm app.jar manifest -C root .
python3 - <<'PY'
import zipfile
with zipfile.ZipFile('settings +.jar', 'w', compression=zipfile.ZIP_DEFLATED) as z:
    z.writestr('META-INF/MANIFEST.MF', 'Manifest-Version: 1.0\r\nMulti-Release: true\r\n\r\n')
    for version in (8, 17, 21, 25):
        prefix = '' if version == 8 else f'META-INF/versions/{version}/'
        z.writestr(prefix + 'cfg/choice +.properties',
                   'loader.main=PropertiesProbe$Override\nloader.system=true\n'
                   'loader.args=config ${region:west}\nunjw.probe=' + str(version) + '\n')
PY
url="jar:file://$work/settings+%2B.jar!/cfg/choice+%2B.properties"
compare() {
    local name=$1 location=$2
    shift 2
    "$java" "-Dloader.config.location=$location" "$@" -Dregion=east -jar app.jar tail >ref
    "$cli" compile --java-version "$version" "-Dloader.config.location=$location" "$@" app.jar -o app.wasm
    mv 'settings +.jar' hidden
    "$cli" run -Dregion=east app.wasm -- tail >out
    mv hidden 'settings +.jar'
    diff -u ref out
    echo "PASS Boot JAR configuration $name (Java $version)"
}
compare plain "$url"
compare runtime "$url#runtime"
compare capped "$url#runtime" -Djdk.util.jar.version=17
compare forced "$url" -Djdk.util.jar.enableMultiRelease=force
compare absent "${url%/*}/missing.properties"
compare disabled "$url#runtime" -Djdk.util.jar.enableMultiRelease=false
LOADER_CONFIG_LOCATION="$url" "$java" -jar app.jar >ref
"$cli" run --java-version "$version" --allow-env "LOADER_CONFIG_LOCATION=$url" app.jar >out
diff -u ref out
echo "PASS Boot JAR configuration environment (Java $version)"
printf 'invalid' >invalid.jar
bad="jar:file://$work/invalid.jar!/settings.properties"
if "$cli" compile "-Dloader.config.location=$bad" app.jar >resolved 2>err; then
    echo 'Unexpected resolution of invalid configuration JAR' >&2
    exit 1
fi
grep -Fq 'reading Boot configuration' err
# An archive manifest cannot opt into reading an absolute external JAR.
echo "Loader-Config-Location: $bad" >>manifest
jar c0fm restricted.jar manifest -C root .
"$cli" compile restricted.jar >restricted
echo "PASS Boot configuration boundaries (Java $version)"
# Resolve a main class available only in the directory selected for compilation.
mkdir -p home/plugins
echo 'loader.args=from-home' >home/selected.properties
echo 'public class External { public static void main(String[] args) { System.out.println(args[0]); } }' >External.java
javac --release 17 -d home/plugins External.java
cat >unjw.config.json <<'JSON'
{"wasm": {"args": ["-Dloader.home=home","-Dloader.path=plugins","-Dloader.main=External","-Dloader.config.name=wrong"]}}
JSON
"$java" -Dloader.home=home -Dloader.config.name=selected -Dloader.main=External -Dloader.path=plugins -jar app.jar >ref
grep -Fxq from-home ref
"$cli" --config unjw.config.json compile -- --java-version "$version" -Dloader.config.name=selected app.jar -o external.wasm
mv home saved
"$cli" run external.wasm >out
diff -u ref out
echo "PASS Boot compile settings and overrides (Java $version)"
