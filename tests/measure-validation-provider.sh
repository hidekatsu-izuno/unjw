#!/usr/bin/env bash
# Compare the same application and annotated class with and without validation.
set -euo pipefail
cd "$(dirname "$0")/.."
repo="${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}"
api="$repo/jakarta/validation/jakarta.validation-api/3.1.1/jakarta.validation-api-3.1.1.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for mode in baseline bootstrap validate xml; do
    case "$mode" in
        baseline) body='int count = bean.value == null ? 1 : 0;' ;;
        bootstrap) body='var f = Validation.buildDefaultValidatorFactory(); int count = f.getValidator() == null ? 0 : 1; f.close();' ;;
        validate|xml) body='var f = Validation.buildDefaultValidatorFactory(); int count = f.getValidator().validate(bean).size(); f.close();' ;;
    esac
    cat >"$work/Probe.java" <<JAVA
import jakarta.validation.Validation;
import jakarta.validation.constraints.NotNull;
public class Probe {
    @NotNull String value;
    public static void main(String[] args) {
        Probe bean = new Probe();
        $body
        System.out.println(count);
    }
}
JAVA
    javac --release 17 -cp "$api" -d "$work/$mode" "$work/Probe.java"
    if [[ $mode == xml ]]; then
        meta="$work/$mode/META-INF"
        mkdir -p "$meta"
        cat >"$meta/validation.xml" <<'XML'
<validation-config xmlns="https://jakarta.ee/xml/ns/validation/configuration" version="3.1">
  <constraint-mapping>META-INF/constraints.xml</constraint-mapping>
</validation-config>
XML
        cat >"$meta/constraints.xml" <<'XML'
<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
  <bean class="Probe" ignore-annotations="true">
    <field name="value"><constraint annotation="jakarta.validation.constraints.NotNull"/></field>
  </bean>
</constraint-mappings>
XML
    fi
    jar cfe "$work/$mode.jar" Probe -C "$work/$mode" .
    target/debug/unjw wasm --java-version 25 "$work/$mode.jar" -o "$work/$mode.wasm"
    printf '%s %s bytes\n' "$mode" "$(wc -c <"$work/$mode.wasm")"
    result=$(target/debug/unjw run "$work/$mode.wasm")
    [[ "$result" == 1 ]] || { echo "Unexpected $mode result: $result" >&2; exit 1; }
done
