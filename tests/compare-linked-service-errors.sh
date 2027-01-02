#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath target/debug/unjw)
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
loader=${1:+$(realpath "$1")}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release "$release" -Xlint:-options -d "$work/app" tests/fixtures/LinkedServiceErrorsProbe.java
cd "$work"
service=META-INF/services/java.lang.Runnable
mkdir -p {app,broken,valid,retry,repeat}/META-INF/services
printf 'LinkedServiceErrorsProbe$First\n# comment\r\nbad name\n' >"app/$service"
printf '# comment\r9invalid\n' >"broken/$service"
printf '%s\n' 'LinkedServiceErrorsProbe$First' missing.Provider 'LinkedServiceErrorsProbe$Wrong' \
    'LinkedServiceErrorsProbe$Last' 'LinkedServiceErrorsProbe$Last' >"valid/$service"
printf '%s\n' 'LinkedServiceErrorsProbe$Retry' 'LinkedServiceErrorsProbe$Retry' >>"valid/$service"
printf '%s\n' missing.Provider 'LinkedServiceErrorsProbe$Wrong' 'LinkedServiceErrorsProbe$Last' \
    'LinkedServiceErrorsProbe$Retry' >"retry/$service"
echo 'LinkedServiceErrorsProbe$Retry' >"repeat/$service"
jar cf retry.jar -C retry .
jar cf repeat.jar -C repeat .
jar cf broken.jar -C broken .
jar cf valid.jar -C valid .
if [[ -n $loader ]]; then
    mkdir -p root/BOOT-INF/lib
    (cd root && jar xf "$loader" org)
    mv app root/BOOT-INF/classes
    mv broken.jar valid.jar retry.jar repeat.jar root/BOOT-INF/lib/
    printf 'Main-Class: org.springframework.boot.loader.launch.JarLauncher\nStart-Class: LinkedServiceErrorsProbe\n' >manifest
    (cd root && jar c0fm ../app.jar ../manifest org BOOT-INF/classes BOOT-INF/lib/{broken,valid,retry,repeat}.jar)
else
    echo 'Class-Path: broken.jar valid.jar retry.jar repeat.jar' >manifest
    jar cfme app.jar manifest LinkedServiceErrorsProbe -C app .
fi
"$java" -jar app.jar >expected
grep -q '<config0>:3:' expected
grep -q '<config1>:2:' expected
[[ $(grep -cx last expected) == 2 ]]
"$cli" wasm --java-version "$release" app.jar -o app.wasm
mkdir saved
mv ./*.jar saved/
"$cli" run --allow-dir "" app.wasm >actual
diff -u expected actual
echo "PASS LinkedServiceErrorsProbe (Java $release${loader:+, Spring Boot})"
