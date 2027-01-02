#!/usr/bin/env bash
# Compare the same deployment with and without unrelated same-name getters.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/app/WEB-INF/classes"
mkdir -p "$classes"
javac --release 17 -d "$classes" tests/fixtures/PageBean.java
for population in base empty getters; do
    if [[ $population != base ]]; then
        {
            echo 'package fixture; public class Unrelated {'
            for ((i=0; i<64; i++)); do
                echo "public static class Bean$i {"
                if [[ $population == getters ]]; then
                    echo "public String getLabel() { return \"unrelated-$i\"; }"
                fi
                echo '}'
            done
            echo '}'
        } > "$work/Unrelated.java"
        javac --release 17 -d "$classes" "$work/Unrelated.java"
    fi
    for key in 'item[param.key]' 'item.label' 'pageScope[param.slot][param.key]'; do
        printf '<%%@ page session="false" %%><jsp:useBean id="item" class="fixture.PageBean"/>${%s}' \
            "$key" > "$work/app/index.jsp"
        jar cf "$work/app.war" -C "$work/app" .
        "$cli" wasm --java-version 25 "$work/app.war" -o "$work/app.wasm"
        printf '%s\t%s\t%s bytes\n' "$population" "$key" "$(wc -c < "$work/app.wasm")"
    done
done
