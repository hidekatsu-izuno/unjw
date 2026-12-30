#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
api=${UNJW_EL_API:-$HOME/.m2/repository/org/apache/tomcat/embed/tomcat-embed-el/11.0.27/tomcat-embed-el-11.0.27.jar}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probes=(ElManagerProbe ElProcessorProbe ElIdentifierProbe ElOperatorProbe ElEnumComparisonProbe ElFactoryProbe ElProviderProbe ElProviderPropertyProbe ElProviderMissingProbe ElMetadataProbe ElContextProbe ElResolverProbe ElIndexProbe ElLambdaProbe ElConverterProbe ElBeanNameProbe ElImportProbe ElImportConflictProbe ElStaticImportProbe ElImportModuleProbe ElOptionalProbe ElCoercionProbe ElArrayCoercionProbe ElNumericProbe ElBeanResolverProbe ElBeanPropertyProbe ElCustomBeanProbe ElBeanInvokeProbe ElStaticFieldProbe ElStaticInvokeProbe ElRecordProbe ElOverloadProbe)
if (( $# )); then probes=("$@"); fi
for probe in "${probes[@]}"; do
    sources=("tests/fixtures/$probe.java")
    classpath=$api
    case "$probe" in
        ElContextProbe|ElResolverProbe|ElIndexProbe|ElRecordProbe|ElOverloadProbe)
            # Reference the API's own implementations where Tomcat differs.
            repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
            classpath=${UNJW_EL_STANDALONE:-$repo/jakarta/el/jakarta.el-api/6.0.1/jakarta.el-api-6.0.1.jar}
            # Use API 6.0.1 for overload ranking, with an ExpressionFactory
            # provider for the trial and final conversions.
            if [[ $probe == ElOverloadProbe ]]; then classpath="$classpath:$api"; fi
            ;;
    esac
    modules=()
    main=$probe
    if [[ $probe == ElImportModuleProbe ]]; then
        main=eltest.$probe
        mkdir -p "$work/module"
        echo 'module el.fixture { exports published; }' >"$work/module/module-info.java"
        echo 'package published; public class Visible { public static void read() {} }' >"$work/module/Visible.java"
        echo 'package concealed; public class Hidden { public static void write() {} }' >"$work/module/Hidden.java"
        javac --release 17 -d "$work/module-out" "$work/module/"*.java
        jar cf "$work/el.fixture.jar" -C "$work/module-out" .
        modules=(--module-path "$work/el.fixture.jar" --add-modules el.fixture)
    fi
    if [[ $probe == JspElResolverProbe ]]; then
        repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
        jsp=${UNJW_JSP4_API:-$repo/jakarta/servlet/jsp/jakarta.servlet.jsp-api/4.0.0/jakarta.servlet.jsp-api-4.0.0.jar}
        servlet=$repo/jakarta/servlet/jakarta.servlet-api/6.1.0/jakarta.servlet-api-6.1.0.jar
        classpath="$jsp:$servlet:$api"
    fi
    if [[ $probe == ElStaticImportProbe ]]; then
        # Disabled runtime APIs must not contribute members to app classes.
        echo 'package io.opentelemetry.api; public final class GlobalOpenTelemetry {}' >"$work/GlobalOpenTelemetry.java"
        sources+=("$work/GlobalOpenTelemetry.java")
    fi
    if [[ $probe == ElImportProbe ]]; then
        sources+=(tests/fixtures/elimports/Deferred.java)
    fi
    javac --release 17 -cp "$classpath" -d "$work/$probe" "${sources[@]}"
    if [[ $probe == ElProviderProbe ]]; then
        mkdir -p "$work/$probe/META-INF/services"
        echo 'ElProviderProbe$Factory' >"$work/$probe/META-INF/services/jakarta.el.ExpressionFactory"
        classpath="$work/$probe:$api"
    elif [[ $probe == ElProviderPropertyProbe || $probe == ElProviderMissingProbe ]]; then
        # Tomcat's own service registration would hide the property under test.
        classpath="$work/el-without-service.jar"
        python3 - "$api" "$classpath" <<'PYTHON'
import sys
from zipfile import ZipFile
with ZipFile(sys.argv[1]) as source, ZipFile(sys.argv[2], "w") as target:
    for entry in source.infolist():
        if entry.filename != "META-INF/services/jakarta.el.ExpressionFactory":
            target.writestr(entry, source.read(entry))
PYTHON
    fi
    jar cfe "$work/probe.jar" "$main" -C "$work/$probe" .
    "${UNJW_REFERENCE_JAVA:-java}" "${modules[@]}" -cp "$classpath:$work/$probe" "$main" >"$work/expected"
    "$cli" wasm --java-version 17 "${modules[@]}" "$work/probe.jar" -o "$work/probe.wasm"
    if [[ ${UNJW_REPORT_SIZE:-0} == 1 ]]; then echo "$probe Wasm $(wc -c <"$work/probe.wasm") bytes"; fi
    "$cli" run "$work/probe.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    if [[ $probe == ElEnumComparisonProbe ]]; then
        "$cli" run "$work/probe.wasm" -- boundaries
    fi
    if [[ $probe == ElStaticImportProbe ]]; then
        "$cli" wasm --enable-opentelemetry --java-version 17 "$work/probe.jar" -o "$work/otel.wasm"
        "$cli" run "$work/otel.wasm" -- enabled >"$work/enabled"
        echo 'io.opentelemetry.api.GlobalOpenTelemetry' >"$work/runtime"
        diff -u "$work/runtime" "$work/enabled"
        echo "PASS $probe runtime OpenTelemetry"
    fi
    if [[ $probe == ElProviderPropertyProbe ]]; then
        mkdir -p "$work/home/lib" "$work/empty"
        config="$work/home/lib/el.properties"
        for mode in file blank invalid denied; do
            home="$work/home"
            guest=/jdk
            case $mode in
                file) printf '%s\n' 'jakarta.el.ExpressionFactory=wrong.Factory' \
                    'jakarta.el.Expression\u0046actory=ElProviderPropertyProbe$\' '  Factory  ' >"$config" ;;
                blank) echo 'jakarta.el.ExpressionFactory=  ' >"$config" ;;
                invalid) echo 'unrelated=\uZZZZ' >"$config" ;;
                denied) home="$work/empty"; guest="$work/home" ;; # invalid file outside the guest mount
            esac
            "${UNJW_REFERENCE_JAVA:-java}" -cp "$classpath:$work/$probe" "$main" "$home" "$mode" >"$work/expected"
            "$cli" run --allow-dir "$home::/jdk" "$work/probe.wasm" -- "$guest" "$mode" >"$work/actual"
            diff -u "$work/expected" "$work/actual"
            echo "PASS $probe $mode"
        done
    fi
    echo "PASS $probe"
done
