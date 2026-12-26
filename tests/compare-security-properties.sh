#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
default_home="$work/xdg/unjw"
if [[ $(uname) == Darwin ]]; then default_home="$work/home/Library/Application Support/unjw"; fi
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/{SecurityPropertiesProbe,SecuritySettingsUseProbe}.java
jar cfe "$work/probe.jar" SecurityPropertiesProbe -C "$work/classes" .
jar cfe "$work/use.jar" SecuritySettingsUseProbe -C "$work/classes" .
mkdir "$work/input"
cat >"$work/input/extra" <<'PROPERTIES'
app.key=before
app\u002ekey=\u0020custom value\u0020
app.empty=
app.\ud800=surrogate
keystore.type=ignored
keystore.type=\u006aKs\u0020
keystore.type.compat=false
certstore.type=Collection\u0020
certpathbuilder.type=MyBuilder
certpathvalidator.type=MyValidator
jdk.epkcs8.defaultAlgorithm=PBEWithHmacSHA256AndAES_256
ssl.KeyManagerFactory.algorithm=MyKeys
ssl.TrustManagerFactory.algorithm=MyTrust
jdk.sasl.disabledMechanisms=PLAIN,\
    EXTERNAL
PROPERTIES
cp "$work/input/extra" "$work/input/with space"
: >"$work/input/empty"
printf 'keystore.type=first\nbad=\\u00xx\nkeystore.type=last\n' >"$work/input/bad"
printf 'keystore.type=before\ninclude extra\nssl.KeyManagerFactory.algorithm=after\n' >"$work/input/nested"
printf 'include ./cycle\n' >"$work/input/cycle"
printf 'include missing\n' >"$work/input/unresolved"
if (($# == 0)); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    settings=$("$java" -XshowSettings:properties -version 2>&1)
    version=$(awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }' <<<"$settings")
    "$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
    for mode in default extra url replace empty missing replace-missing bad replace-bad nested cycle unresolved; do
        ref=()
        guest=()
        if [[ $mode != default ]]; then
            prefix=
            name=$mode
            protocol=
            case "$mode" in
                url) protocol=file:; name=with%20space ;;
                replace) prefix==; name=extra ;;
                empty) prefix== ;;
                replace-*) prefix==; name=${mode#replace-} ;;
            esac
            ref=("-Djava.security.properties=$prefix$protocol$work/input/$name")
            guest=("-Djava.security.properties=$prefix$protocol/data/$name")
        fi
        "$java" "${ref[@]}" -jar "$work/probe.jar" >"$work/reference"
        "$cli" run --allow-dir "$work/input::/data" "${guest[@]}" "$work/probe.wasm" >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        if [[ $mode == default ]]; then
            "$cli" run --allow-dir "" "-Djava.security.properties=$work/input/extra" "$work/probe.wasm" >"$work/actual"
            diff -u "$work/reference" "$work/actual"
        fi
        echo "PASS SecurityPropertiesProbe Java $version ($mode)"
    done
    # Only the reference JVM needs its module image. Do not mount it in the guest.
    refhome="$work/reference-$version"
    guesthome="$work/home-$version"
    subdir=conf
    if [[ $version == 8 ]]; then subdir=lib; fi
    mkdir -p "$refhome/$subdir/security" "$guesthome/$subdir/security"
    if [[ $subdir == conf ]]; then
        home=$(sed -n 's/^ *java.home = //p' <<<"$settings")
        ln -s "$home/lib" "$refhome/lib"
    fi
    for allow in false true; do
        cat >"$refhome/$subdir/security/java.security" <<PROPERTIES
keystore.type=master
certstore.type=MasterStore
certpathbuilder.type=MasterBuilder
certpathvalidator.type=MasterValidator
security.overridePropertiesFile=$allow
PROPERTIES
        cp "$refhome/$subdir/security/java.security" "$guesthome/$subdir/security/"
        "$java" "-Djava.home=$refhome" "-Djava.security.properties=$work/input/extra" -jar "$work/probe.jar" >"$work/reference"
        for mount in /jdk "$default_home"; do
            args=()
            if [[ $mount == /jdk ]]; then args=(-Djava.home=/jdk); fi
            HOME="$work/home" XDG_CONFIG_HOME="$work/xdg" "$cli" run --allow-dir "$guesthome::$mount" --allow-dir "$work/input::/data" "${args[@]}" \
                -Djava.security.properties=/data/extra "$work/probe.wasm" >"$work/actual"
            diff -u "$work/reference" "$work/actual"
        done
        echo "PASS SecurityPropertiesProbe Java $version (master override $allow)"
    done
    "$cli" wasm --java-version "$version" "$work/use.jar" -o "$work/use.wasm"
    for mode in empty extra; do
        "$java" "-Djava.security.properties=$work/input/$mode" -jar "$work/use.jar" >"$work/reference"
        "$cli" run --allow-dir "$work/input::/data" "-Djava.security.properties=/data/$mode" "$work/use.wasm" >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        echo "PASS SecuritySettingsUseProbe Java $version ($mode)"
    done
done
