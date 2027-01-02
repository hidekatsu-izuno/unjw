#!/usr/bin/env bash
# Compare PropertiesLauncher bootstrap settings and home manifest precedence.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/home/META-INF" "$work/root/BOOT-INF/classes"
(cd "$work/root" && jar xf "$loader")
javac --release 17 -d "$work/root/BOOT-INF/classes" tests/fixtures/boot/PropertiesProbe.java
cat >"$work/manifest" <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: PropertiesProbe
Loader-Args: archive
Loader-Config-Name: packaged
MANIFEST
echo 'loader.args=packaged' >"$work/root/packaged.properties"
echo 'loader.args=selected' >"$work/root/selected.properties"
jar c0fm "$work/app.jar" "$work/manifest" -C "$work/root" .
cd "$work"
compare() {
    local scenario=$1
    shift
    "$reference" "$@" -jar "$work/app.jar" tail >reference
    "$cli" run --java-version "$version" "$@" "$work/app.jar" -- tail >actual
    diff -u reference actual
    echo "PASS PropertiesLauncher $scenario (Java $version)"
}
cat >home/META-INF/MANIFEST.MF <<'MANIFEST'
Manifest-Version: 1.0
Start-Class: PropertiesProbe$Override
Loader-Config-Name: ${profile:custom}
Loader-Args: home ${region:local}
Loader-System: true

MANIFEST
echo 'unjw.probe=published' >home/custom.properties
compare home -Dloader.home=home
compare user-dir "-Duser.dir=$work/home"
compare expanded-home '-Dloader.home=${base}/home' "-Dbase=$work" -Dregion=west
compare config-name -Dloader.home=home '-Dloader.config.name=${profile:custom}' -Dprofile=selected
compare config-location -Dloader.home=home '-Dloader.config.location=classpath:${profile}.properties' -Dprofile=selected
printf 'loader.main=PropertiesProbe\nloader.args=file\n' >home/custom.properties
compare properties -Dloader.home=home
compare explicit -Dloader.home=home -Dloader.system=false '-Dloader.main=PropertiesProbe$Override' -Dloader.args=explicit
# A home launcher manifest can supply an external entry point. Verify the
# packaged fallback for Loader-Args and ignore unrelated Main-Class metadata.
mkdir home/plugins
cat >External.java <<'JAVA'
public class External {
    public static void main(String[] args) {
        System.out.println("external");
        PropertiesProbe.main(args);
    }
}
JAVA
javac --release 17 -classpath root/BOOT-INF/classes -d home/plugins External.java
cat >home/META-INF/MANIFEST.MF <<'MANIFEST'
Manifest-Version: 1.0
Main-Class: ignored.Main
Start-Class: External
Loader-Path: plugins
Loader-Config-Location: classpath:home.properties
Loader-System: true

MANIFEST
echo 'unjw.probe=compiled' >root/home.properties
jar c0fm app.jar manifest -C root .
compare external -Dloader.home=home
(cd home && "$reference" -jar ../app.jar tail >../reference &&
    "$cli" wasm --java-version "$version" ../app.jar -o ../app.wasm)
mv home removed
mv app.jar removed/
"$cli" run app.wasm -- tail >actual
diff -u reference actual
echo "PASS PropertiesLauncher standalone home configuration (Java $version)"
