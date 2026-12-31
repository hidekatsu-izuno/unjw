#!/usr/bin/env bash
# Keep the annotated beans. Separate callback registration, default provider lookup and delegation.
set -euo pipefail
cd "$(dirname "$0")/.."
repo="${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}"
api="$repo/jakarta/validation/jakarta.validation-api/3.1.1/jakarta.validation-api-3.1.1.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
main=ValidationDynamicElProbe
modes=(standard custom lookup delegated)
case ${1:-} in
    --overrides)
        main=ValidationMappingMessageOverrideProbe
        modes=(fixed forwarded)
        ;;
    --resolvers)
        api="$api:$repo/jakarta/el/jakarta.el-api/6.0.0/jakarta.el-api-6.0.0.jar"
        modes=(custom method invoke Map Record StaticField Bean)
        ;;
    --profile|"") ;;
    *) echo "usage: $0 [--profile|--resolvers|--overrides]" >&2; exit 2 ;;
esac
for mode in "${modes[@]}"; do
    cp "tests/fixtures/$main.java" "$work/$main.java"
    if [[ $main == ValidationDynamicElProbe && $mode != delegated ]]; then
        sed 's/return base.interpolate(\(expr .*\), context, Locale.US);/return \1;/' \
            "tests/fixtures/$main.java" >"$work/$main.java"
        grep -q 'return expr ' "$work/$main.java"
    fi
    case "$mode" in
        standard) sed -i '/config.messageInterpolator(new Delegate/d; /static class Delegate /,/^    }$/d' "$work/$main.java" ;;
        fixed)
            # Keep the XML, numeric override and validator unchanged.
            sed -i -E 's/@OverridesAttribute\(constraint = (Min|Max|Custom).class, name = "message"\) //' "$work/$main.java"
            ! grep -q 'name = "message"' "$work/$main.java" || exit 1
            ;;
        lookup|delegated|forwarded) ;;
        *)
            sed -i 's/config.getDefaultMessageInterpolator()/null/' "$work/$main.java"
            # Change only the new entry point in the custom interpolator case.
            case "$mode" in
                custom) : ;;
                method) probe='Child.class.getMethod("getCode")' ;;
                invoke) probe='Child.class.getMethod("getCode").invoke(new Child())' ;;
                *) probe="new jakarta.el.${mode}ELResolver().getValue(null,args,args)" ;;
            esac
            if [[ $mode != custom ]]; then
                sed -i "/var config =/i\\        if(args.length>10) $probe;" "$work/$main.java"
            fi
            ;;
    esac
    javac --release 17 -cp "$api" -d "$work/$mode" "$work/$main.java"
    entry=$main
    if [[ $main == ValidationMapping* ]]; then entry="example.$main"; fi
    test -f "$work/$mode/${entry//.//}.class"
    jar cfe "$work/$mode.jar" "$entry" -C "$work/$mode" .
    if [[ ${1:-} == --profile ]]; then
        continue
    fi
    target/debug/unjw wasm --java-version 25 "$work/$mode.jar" -o "$work/$mode.wasm"
    printf '%s %s bytes\n' "$mode" "$(wc -c <"$work/$mode.wasm")"
done
if [[ ${1:-} == --profile ]]; then
    UNJW_MEASURE_DIR="$work" cargo test --offline --locked --lib \
        size_profile::validation_el_code_sizes -- --ignored --nocapture
fi
