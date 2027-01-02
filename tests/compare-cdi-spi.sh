#!/usr/bin/env bash
# Only application class files go into each JAR. unjw supplies the CDI interfaces.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${CDI_API_JAR:-$repo/jakarta/enterprise/jakarta.enterprise.cdi-api/4.1.0/jakarta.enterprise.cdi-api-4.1.0.jar}
api+=":$repo/jakarta/inject/jakarta.inject-api/2.0.1/jakarta.inject-api-2.0.1.jar"
api+=":$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"
legacy=${UNJW_CDI2:-$repo/javax/enterprise/cdi-api/2.0.SP1/cdi-api-2.0.SP1.jar}
legacy+=":$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
legacy+=":$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then
    set -- CdiContextProbe CdiSeProbe CdiProviderProbe
    if (( version >= 11 )); then set -- "$@" CdiSpiProbe; fi
fi
for probe in "$@"; do
    for namespace in jakarta javax; do
        cp=$api
        if [[ $namespace == javax ]]; then
            cp=$legacy
        elif (( version < 11 )); then
            continue
        fi
        dir="$work/$namespace-$probe"
        mkdir -p "$dir"
        sed "s/jakarta\./$namespace./g" "tests/fixtures/$probe.java" >"$dir/$probe.java"
        if [[ $namespace == javax && $probe == CdiProviderProbe ]]; then
            sed -i '/BEGIN CDI 4/,/END CDI 4/d' "$dir/$probe.java"
        fi
        javac --release "$version" -Xlint:-options -cp "$cp" -d "$dir/classes" "$dir/$probe.java"
        cases=(default)
        if [[ $probe == CdiProviderProbe ]]; then
            mkdir -p "$dir/classes/META-INF/services"
            printf '%s\n' 'CdiProviderProbe$Low' 'CdiProviderProbe$High' > \
                "$dir/classes/META-INF/services/$namespace.enterprise.inject.spi.CDIProvider"
        elif [[ $probe == CdiSeProbe ]]; then
            cases=(absent single multiple broken)
            mkdir -p "$dir/classes/META-INF/services"
            service="$dir/classes/META-INF/services/$namespace.enterprise.inject.se.SeContainerInitializer"
        fi
        for scenario in "${cases[@]}"; do
            case $scenario in
                single) printf '%s\n' 'CdiSeProbe$Provider' >"$service" ;;
                multiple) printf '%s\n' 'CdiSeProbe$Provider' 'CdiSeProbe$Second' >"$service" ;;
                broken) printf '%s\n' 'CdiSeProbe$Broken' >"$service" ;;
            esac
            jar cfe "$dir/app.jar" "$probe" -C "$dir/classes" .
            "$java" -cp "$dir/app.jar:$cp" "$probe" >"$dir/reference"
            "$cli" wasm --java-version "$version" "$dir/app.jar" -o "$dir/app.wasm"
            mv "$dir/app.jar" "$dir/original.jar"
            "$cli" run "$dir/app.wasm" >"$dir/actual"
            diff -u "$dir/reference" "$dir/actual"
            echo "PASS $namespace $probe (Java $version, $scenario)"
        done
    done
done
