#!/usr/bin/env bash
# Check the first client flight in memory. No network or test certificate needed.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/TlsDisabledProbe.java
jar cfe "$work/probe.jar" TlsDisabledProbe -C "$work/classes" .
if (($# == 0)); then set -- java; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { print $3 }')
    version=${version#1.}
    "$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
    for rule in 'TLSv1.2' 'tlsV1.3' 'TLS_AES_128_GCM_SHA256' 'TLSv1.2, TLS_AES_256_GCM_SHA384' 'AES' ''; do
        echo "jdk.tls.disabledAlgorithms=$rule" >"$work/limits"
        "$java" -Djava.security.properties="$work/limits" -jar "$work/probe.jar" >"$work/ref"
        "$cli" run --allow-dir "$work::/data" -Djava.security.properties=/data/limits "$work/probe.wasm" >"$work/out"
        diff -u "$work/ref" "$work/out"
        "$cli" run "$work/probe.wasm" -- "$rule" >"$work/set"
        diff -u "$work/ref" "$work/set"
    done
    # Compare two successive policies with fresh JVMs, avoiding the JDK's cache.
    for rule in TLSv1.2 TLSv1.3; do "$java" -jar "$work/probe.jar" "$rule"; done >"$work/ref"
    "$cli" run "$work/probe.wasm" -- TLSv1.2 TLSv1.3 >"$work/out"
    diff -u "$work/ref" "$work/out"
    "$cli" run "$work/probe.wasm" -- 'RSA keySize typo' >"$work/out"
    [[ $(grep -c ' blocked$' "$work/out") == 3 ]]
    echo "PASS disabled TLS algorithms (Java $version)"
done

# Wildcards follow OpenJDK 25 even for targets predating the backport.
# Compare all three explicit offers, including an anchored non-match.
while read -r pattern expected; do
    printf 'jdk.tls.disabledAlgorithms=%s\n' "$pattern" >"$work/limits"
    for release in 8 11 17 21 25; do
        if [[ ! -f $work/$release.wasm ]]; then
            "$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/$release.wasm"
            "$cli" run "$work/$release.wasm" >"$work/default"
            [[ $(grep -c ' offered$' "$work/default") == 3 ]] || {
                echo "failed default TLS offers for $release" >&2
                cat "$work/default" >&2
                exit 1
            }
        fi
        "$cli" run --allow-dir "$work::/data" -Djava.security.properties=/data/limits "$work/$release.wasm" >"$work/out"
        actual=$(awk '{print $3}' "$work/out" | paste -sd ' ' -)
        [[ $actual == "$expected" ]] || { echo "$release $pattern $actual" >&2; exit 1; }
    done
done <<'CASES'
TLS_AES_* offered blocked blocked
TLS_*_128_*SHA256 blocked blocked offered
TLS_**_SHA384 offered offered blocked
TLS_*_SHA offered offered offered
TLS_* blocked blocked blocked
TLS_aes_* offered offered offered
TLS_AES_*_GCM_SHA256 offered blocked offered
CASES
echo 'PASS TLS wildcard matrix (35 cases)'
