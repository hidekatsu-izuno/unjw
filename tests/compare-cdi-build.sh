#!/usr/bin/env bash
# Compare CDI build SPI calls made by application code, with only provider classes in the JAR.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
if (( version < 11 )); then
    echo "The CDI 4.1 reference API requires Java 11 or later" >&2
    exit 1
fi
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${CDI_API_JAR:-$repo/jakarta/enterprise/jakarta.enterprise.cdi-api/4.1.0/jakarta.enterprise.cdi-api-4.1.0.jar}
model=${CDI_MODEL_JAR:-$repo/jakarta/enterprise/jakarta.enterprise.lang-model/4.1.0/jakarta.enterprise.lang-model-4.1.0.jar}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [[ ! -f $model ]]; then
    # Isolate the language model so that Weld's own services cannot affect discovery.
    weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
    weld=$(realpath "$weld")
    model=$work/model
    mkdir "$model"
    (cd "$model" && jar xf "$weld" jakarta/enterprise/lang/model)
fi
if (( $# == 0 )); then set -- CdiBuildProbe CdiBuildServicesProbe CdiBuildAnnotationsProbe; fi
for probe in "$@"; do
    dir="$work/$probe"
    services=$dir/classes/META-INF/services
    mkdir -p "$services"
    javac --release "$version" -Xlint:-options -cp "$api:$model" -d "$dir/classes" "tests/fixtures/$probe.java"
    prefix=$services/jakarta.enterprise.inject.build.compatible.spi
    if [[ $probe == CdiBuildProbe ]]; then
        printf '%s\n' 'CdiBuildProbe$Extension' >"$prefix.BuildCompatibleExtension"
        cases=(model)
    elif [[ $probe == CdiBuildAnnotationsProbe ]]; then
        cases=(annotations)
    else
        cases=(absent priority broken)
    fi
    for scenario in "${cases[@]}"; do
        case $scenario in
            priority) printf '%s\n' 'CdiBuildServicesProbe$Low' 'CdiBuildServicesProbe$High' >"$prefix.BuildServices" ;;
            broken) printf '%s\n' 'CdiBuildServicesProbe$Broken' >"$prefix.BuildServices" ;;
        esac
        jar cfe "$dir/app.jar" "$probe" -C "$dir/classes" .
        "$java" -cp "$dir/app.jar:$api:$model" "$probe" >"$dir/reference"
        "$cli" wasm --java-version "$version" "$dir/app.jar" -o "$dir/app.wasm"
        mv "$dir/app.jar" "$dir/original.jar"
        "$cli" run "$dir/app.wasm" >"$dir/actual"
        diff -u "$dir/reference" "$dir/actual"
        echo "PASS $probe (Java $version, $scenario)"
    done
done
