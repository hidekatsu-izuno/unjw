#!/usr/bin/env bash
# The reference API JAR is deliberately absent from the deployment.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
legacy=${UNJW_REST_LEGACY_API:-$repo/javax/ws/rs/javax.ws.rs-api/2.1.1/javax.ws.rs-api-2.1.1.jar}
# Only the OpenJDK reference process needs an implementation of RuntimeDelegate.
provider=${UNJW_REST_REFERENCE_PROVIDER:-$repo/org/glassfish/jersey/core/jersey-common/4.0.0/jersey-common-4.0.0.jar:$repo/jakarta/inject/jakarta.inject-api/2.0.1/jakarta.inject-api-2.0.1.jar}
if (( $# == 0 )); then set -- RestCacheProbe RestCookieProbe RestUriProbe RestLinkProbe RestShutdownProbe RestMapProbe RestEntityProbe RestMediaProbe RestResponseProbe RestExceptionsProbe RestGenericProbe RestBuilderProbe RestContractProbe RestCoreProbe RestExtProbe RestClientProbe RestDelegateProbe RestBuiltinDelegateProbe RestConfigurationProbe RestPartProbe RestBodyProbe; fi
failed=0
for probe in "$@"; do
    for namespace in jakarta javax; do
        classpath=$api
        if [[ $namespace == javax ]]; then
            case "$probe" in RestContractProbe|RestMapProbe|RestGenericProbe|RestBuilderProbe|RestEntityProbe|RestExceptionsProbe) ;; *) continue ;; esac
            classpath=$legacy
        fi
        out=$work/$namespace-$probe
        sed "s/^import jakarta\.ws\.rs\./import $namespace.ws.rs./" "tests/fixtures/$probe.java" > "$work/$probe.java"
        javac --release 17 -cp "$classpath" -d "$out" "$work/$probe.java"
        jar cfe "$out.jar" "$probe" -C "$out" .
        case "$probe" in
            # jersey-common alone has no multipart implementation.
            RestBodyProbe) echo 'PASS response bodies' > "$out.expected" ;;
            RestPartProbe) printf 'PASS EntityPart\n' > "$out.expected" ;;
            RestConfigurationProbe|RestBuiltinDelegateProbe|RestCacheProbe|RestCookieProbe|RestUriProbe|RestLinkProbe|RestMediaProbe|RestResponseProbe|RestExceptionsProbe)
                # The legacy archive runs through unjw's javax aliases. Its
                # reference is the same program using the Jakarta 4 provider.
                if [[ $namespace == javax ]]; then
                    cp "$work/jakarta-$probe.expected" "$out.expected"
                else
                    reference=$provider
                    if [[ $probe == RestConfigurationProbe ]]; then
                        reference="$repo/org/glassfish/jersey/core/jersey-server/4.0.0/jersey-server-4.0.0.jar:$reference"
                    fi
                    java -cp "$out.jar:$classpath:$reference" "$probe" > "$out.expected"
                fi ;;
            *) java -cp "$out.jar:$classpath" "$probe" > "$out.expected" ;;
        esac
        args=()
        if [[ $probe == RestBuiltinDelegateProbe || $probe == RestConfigurationProbe ]]; then
            args=(-- check-spec)
        fi
        if [[ $probe == RestResponseProbe ]]; then args=(-- check-status-range); fi
        if [[ $probe == RestLinkProbe ]]; then args=(-- check-quoted-semicolon); fi
        if target/debug/unjw run --java-version 25 "$out.jar" "${args[@]}" > "$out.actual" &&
           diff -u "$out.expected" "$out.actual"; then
            echo "PASS $probe ($namespace)"
        else
            cat "$out.actual" >&2
            echo "FAIL $probe ($namespace)" >&2
            failed=1
        fi
        if [[ $probe == RestDelegateProbe ]]; then
            for discovery in property file malformed denied service; do
                if [[ $discovery == service ]]; then
                    mkdir -p "$out/META-INF/services"
                    echo 'RestDelegateProbe$Delegate' > "$out/META-INF/services/jakarta.ws.rs.ext.RuntimeDelegate"
                fi
                jar cfe "$out.jar" "$probe" -C "$out" .
                mkdir -p "$work/home/lib" "$work/empty"
                config="$work/home/lib/jaxrs.properties"
                home="$work/home"
                guest=/jdk
                reference=property
                case "$discovery" in
                    file) printf '%s\n' 'jakarta.ws.rs.ext.RuntimeDelegate=invalid.Missing' \
                              'jakarta.ws.rs.ext.Runtime\u0044elegate=RestDelegateProbe$Delegate' > "$config" ;;
                    malformed) printf '%s\n' 'jakarta.ws.rs.ext.RuntimeDelegate=invalid.Missing' \
                                   'broken=\uZZZZ' > "$config" ;;
                    denied|service)
                        echo 'jakarta.ws.rs.ext.RuntimeDelegate=invalid.Missing' > "$config"
                        if [[ $discovery == denied ]]; then
                            home="$work/empty"
                            guest="$work/home"
                        else
                            reference=service
                        fi ;;
                esac
                java -cp "$out.jar:$classpath" "$probe" "$reference" > "$out.expected"
                if target/debug/unjw run --java-version 25 --allow-dir "$home::/jdk" "$out.jar" -- "$discovery" "$guest" > "$out.actual" &&
                   diff -u "$out.expected" "$out.actual"; then
                    echo "PASS $probe ($discovery)"
                else
                    echo "FAIL $probe ($discovery)" >&2
                    failed=1
                fi
            done
        fi
    done
done
exit "$failed"
