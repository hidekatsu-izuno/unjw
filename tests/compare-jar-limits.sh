#!/usr/bin/env bash
# One signed app, three paths to its signing certificates.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=$PWD/target/debug/unjw
cd "$work"
javac --release 8 -Xlint:-options -d classes "$OLDPWD/tests/fixtures/JarLimitsProbe.java"
echo 'resource' >classes/payload
jar cfe fixture.jar JarLimitsProbe -C classes .
cp fixture.jar ec.jar
keytool -genkeypair -alias ec -keyalg EC -groupname secp256r1 -dname CN=EC \
    -keystore keys.p12 -storepass changeit -validity 2 >/dev/null
jarsigner -keystore keys.p12 -storepass changeit -sigalg SHA256withECDSA \
    -digestalg SHA-256 ec.jar ec >/dev/null
for hash in 256 384; do
    keytool -genkeypair -alias "key$hash" -keyalg RSA -keysize 2048 -dname "CN=Signer$hash" \
        -keystore keys.p12 -storepass changeit -validity 2 >/dev/null
    jarsigner -keystore keys.p12 -storepass changeit -sigalg "SHA${hash}withRSA" \
        -digestalg SHA-256 fixture.jar "key$hash" >/dev/null
done
if (($# == 0)); then set -- java; fi
mkdir guest

for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { print $3 }')
    version=${version#1.}
    cp fixture.jar guest/
    if [[ ${REFERENCE_ONLY:-} != 1 ]]; then
        "$cli" wasm --java-version "$version" fixture.jar -o app.wasm
    fi
    for rule in '' SHA256 SHA384 SHA256withRSA SHA384withRSA 'RSA keySize < 3072' \
            'RSA keySize < 2048' 'SHA384 denyAfter 2000-01-01' 'SHA384 denyAfter 2100-01-01'; do
        echo "jdk.jar.disabledAlgorithms=$rule" >guest/limits
        "$java" "-Djava.security.properties=$work/guest/limits" -jar fixture.jar >expected
        if [[ ${REFERENCE_ONLY:-} == 1 ]]; then
            echo "$version $rule $(paste -sd, expected)"
            continue
        fi
        "$cli" run --allow-dir "$work/guest::." -Djava.security.properties=limits app.wasm >actual
        diff -u expected actual || { echo "failed: $rule" >&2; exit 1; }
    done
    cp ec.jar guest/fixture.jar
    if [[ ${REFERENCE_ONLY:-} != 1 ]]; then
        "$cli" wasm --java-version "$version" ec.jar -o app.wasm
    fi
    for rule in '' SHA256withECDSA 'EC keySize < 384' 'EC keySize < 256' secp256r1 secp384r1; do
        echo "jdk.jar.disabledAlgorithms=$rule" >guest/limits
        (cd guest && "$java" "-Djava.security.properties=$work/guest/limits" -jar fixture.jar) >expected
        if [[ ${REFERENCE_ONLY:-} == 1 ]]; then
            echo "$version $rule $(paste -sd, expected)"
            continue
        fi
        "$cli" run --allow-dir "$work/guest::." -Djava.security.properties=limits app.wasm >actual
        diff -u expected actual || { echo "failed EC: $rule" >&2; exit 1; }
    done
    if [[ ${REFERENCE_ONLY:-} != 1 ]]; then
        # unjw picks up runtime changes on the next archive, even after class loading.
        printf 'class 1\npayload 0\npayload 0\n' >expected
        "$cli" run --allow-dir "$work/guest::." app.wasm -- 'include jdk.disabled.namedCurves' secp256r1 >actual
        diff -u expected actual
    fi
    echo "PASS signed JAR limits (Java $version)"
done

# Exercise the shared defaults including Java 8/11 named curve includes,
# even on machines with only a newer reference JVM.
if [[ ${REFERENCE_ONLY:-} != 1 ]]; then
    printf 'class 1\npayload 1\npayload 1\n' >expected
    for version in 8 11 17 21 25; do
        "$cli" wasm --java-version "$version" ec.jar -o app.wasm
        "$cli" run --allow-dir "$work/guest::." app.wasm >actual
        diff -u expected actual || { echo "failed defaults: $version" >&2; exit 1; }
    done
    echo 'PASS default signed JAR limits (5 targets)'
fi
