#!/usr/bin/env bash
# Same classfiles and EL calls in both JARs. Only the explicit provider varies.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=target/debug/unjw
api=${UNJW_EL_API:-$HOME/.m2/repository/org/apache/tomcat/embed/tomcat-embed-el/11.0.27/tomcat-embed-el-11.0.27.jar}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
main=ElCustomBeanProbe
provider='$BeanBeanInfo'
mkdir "$work/classes" "$work/provider"
sed -e 's/readText/getText/g' -e 's/replaceText/setText/g' \
    "tests/fixtures/$main.java" > "$work/$main.java"
javac --release 17 -cp "$api" -d "$work/classes" "$work/$main.java"
mv "$work/classes/$main$provider.class" "$work/provider/"
printf 'original\nupdated\n' > "$work/expected"
for mode in automatic explicit; do
    if [[ $mode == explicit ]]; then
        cp "$work/provider/$main$provider.class" "$work/classes/"
    fi
    jar cfe "$work/$mode.jar" "$main" -C "$work/classes" .
    java -cp "$api:$work/$mode.jar" "$main" > "$work/reference"
    diff -u "$work/expected" "$work/reference"
    if [[ ${1:-} == --profile ]]; then continue; fi
    "$cli" wasm --java-version 17 "$work/$mode.jar" -o "$work/$mode.wasm"
    printf '%s\t%s bytes\n' "$mode" "$(wc -c < "$work/$mode.wasm")"
    "$cli" run "$work/$mode.wasm" > "$work/actual"
    diff -u "$work/reference" "$work/actual"
done
if [[ ${1:-} == --profile ]]; then
    UNJW_MEASURE_DIR="$work" cargo test --offline --locked --lib \
        size_profile::bean_info_code_sizes -- --ignored --nocapture
fi
