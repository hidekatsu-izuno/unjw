#!/usr/bin/env bash
# The API jars are only present on the javac and reference JVM classpaths.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- Jaxb{Element,Annotation,Adapter,Attachment,Mtom,HelperReader,HelperWriter,DefaultHandler,Util,Factory,Binder,Listener,GenerateSchema,Dom,Error,Event,Converter,Adapted,Rules,Property,Choice,Subtype,Schema,Source,Wrapped,Facade,Location,Binding}Probe; fi
failed=0
for namespace in jakarta javax; do
    if [[ $namespace == jakarta ]]; then
        activation=${UNJW_JAXB_ACTIVATION_API:-$repo/jakarta/activation/jakarta.activation-api/2.1.4/jakarta.activation-api-2.1.4.jar}
        api=${UNJW_JAXB_API:-$repo/jakarta/xml/bind/jakarta.xml.bind-api/4.0.5/jakarta.xml.bind-api-4.0.5.jar}
    else
        activation=${UNJW_JAXB_LEGACY_ACTIVATION_API:-$repo/javax/activation/javax.activation-api/1.2.0/javax.activation-api-1.2.0.jar}
        api=${UNJW_JAXB_LEGACY_API:-$repo/javax/xml/bind/jaxb-api/2.3.1/jaxb-api-2.3.1.jar}
    fi
    for probe in "$@"; do
        path=$work/$namespace-$probe
        main=$probe
        compile_cp=$api
        sources=("$probe.java")
        case "$probe" in
            # Compile callback signatures against the matching Activation API.
            JaxbAttachmentProbe|JaxbMtomProbe) prefix=; compile_cp+=:$activation ;;
            JaxbFactoryProbe) prefix=; sources+=(jaxbfactory/Item.java jaxbregistry/ObjectFactory.java) ;;
            JaxbRulesProbe) prefix=jaxbrules/ ;;
            JaxbSchemaProbe) prefix=jaxbschema/ ;;
            *) prefix= ;;
        esac
        if [[ -n $prefix ]]; then
            main=${prefix%/}.$probe
            sources+=(package-info.java)
        fi
        for src in "${sources[@]}"; do
            mkdir -p "$work/$(dirname "$src")"
            sed "s/^import \(static \)\{0,1\}jakarta\.xml\.bind\./import \1$namespace.xml.bind./;s/^import jakarta\.activation\./import $namespace.activation./" "tests/fixtures/$prefix$src" >"$work/$src"
        done
        javac --release 17 -cp "$compile_cp" -d "$path" "${sources[@]/#/$work/}"
        if [[ $probe == JaxbFactoryProbe ]]; then
            cp tests/fixtures/jaxbfactory/jaxb.index "$path/jaxbfactory/"
        fi
        jar cfe "$path.jar" "$main" -C "$path" .
        reference=${UNJW_REFERENCE_JAVA:-java}
        runner=()
        ref_args=()
        run_args=("$path.wasm")
        if [[ $probe == JaxbHttpProbe ]]; then
            runner=(python3 tests/fixtures/jaxb_http.py)
            run_args+=(--)
        elif [[ $probe == JaxbLocationProbe ]]; then
            mkdir "$path.data"
            ref_args=("$work/reference")
            if [[ $namespace == jakarta ]]; then mkdir "$work/reference"; fi
            run_args=(--allow-dir "$path.data::/xml" "$path.wasm" -- /xml)
        fi
        if [[ $probe =~ ^Jaxb(Attachment|Mtom|Util|Factory|Binder|Listener|GenerateSchema|Binding|Adapted|Property|Choice|Subtype|Schema|Source|Wrapped|Facade|Location|Http|Rules)Probe$ ]]; then
            # Both namespaces use the same binding semantics as the Jakarta RI.
            if [[ $namespace == jakarta ]]; then
                ri=$repo/org/glassfish/jaxb
                cp=$api:$ri/jaxb-runtime/4.0.9/jaxb-runtime-4.0.9.jar:$ri/jaxb-core/4.0.9/jaxb-core-4.0.9.jar
                cp+=:$ri/txw2/4.0.9/txw2-4.0.9.jar:$repo/com/sun/istack/istack-commons-runtime/4.1.2/istack-commons-runtime-4.1.2.jar
                cp+=:$activation
                "${runner[@]}" "$reference" -cp "$path.jar:${UNJW_JAXB_RI:-$cp}" "$main" "${ref_args[@]}" >"$work/$probe.expected"
            fi
            cp "$work/$probe.expected" "$work/expected"
            if [[ $probe == JaxbHttpProbe && $namespace == jakarta ]]; then
                grep -E "^\('(GET|POST)'" "$work/expected" || true
            fi
        else
            "$reference" -cp "$path.jar:$api" "$probe" >"$work/expected"
            if [[ $probe == JaxbConverterProbe ]]; then
                "$reference" -cp "$path.jar:$api" "$probe" custom >>"$work/expected"
            fi
        fi
        if "$cli" wasm --java-version 17 "$path.jar" -o "$path.wasm" &&
           "${runner[@]}" "$cli" run "${run_args[@]}" >"$work/actual" &&
           { [[ $probe != JaxbConverterProbe ]] || "$cli" run "$path.wasm" -- custom >>"$work/actual"; } &&
           diff -u "$work/expected" "$work/actual"; then
            echo "PASS $probe ($namespace)"
        else
            echo "FAIL $probe ($namespace)" >&2
            failed=1
        fi
    done
done
exit "$failed"
