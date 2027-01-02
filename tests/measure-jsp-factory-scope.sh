#!/usr/bin/env bash
# Compare same-signature factories inside and outside the receiver hierarchy.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
classes="$work/app/WEB-INF/classes"
mkdir -p "$classes"
declare -A cost
for variant in control siblings fields implementations; do
    method=produce
    contract=Another
    case $variant in
        control) method=ignored ;;
        implementations) contract=Factory ;;
    esac
    {
        cat <<'JAVA'
package fixture;
public class FactoryScope {
    interface Factory { Object produce(); }
    interface Another {}
    static class Base { public Object produce() { return new PageBean(); } }
    static class Real extends Base implements Factory {}
    static Object pass(Object value) { return relay(value); }
    static Object relay(Object value) { return value; }
    Object stored;
    void save(Object item) { stored = item; }
    public Object getItem() {
        Factory f = new Real();
        save(pass(f.produce()));
        return stored;
    }
JAVA
        for ((i=0; i<64; ++i)); do
            echo "static class Other$i extends Base implements $contract {"
            if [[ $variant == fields ]]; then
                # The same pass method and a same-named but distinct field
                # must not make these values candidates for FactoryScope.stored.
                echo "  Object stored;"
                echo "  void save(Object item) { stored = item; }"
                echo "  Other$i() { save(pass(new Value$i())); }"
                echo "  public Object $method() { return stored; }"
            else
                echo "  public Object $method() { return new Value$i(); }"
            fi
            echo "}"
            echo "public static class Value$i { public String getLabel() { return \"value-$i\"; } }"
        done
        echo '}'
    } >"$work/FactoryScope.java"
    javac --release 17 -d "$classes" tests/fixtures/PageBean.java "$work/FactoryScope.java"
    # Subtract the same WAR without the dynamic lookup so class metadata
    # differences do not count as JSP dispatch code.
    for expr in 'root.item' 'root.item[param.key]'; do
        printf '<%%@ page session="false" %%><jsp:useBean id="root" class="fixture.FactoryScope"/>${%s}' \
            "$expr" >"$work/app/index.jsp"
        jar cf "$work/app.war" -C "$work/app" .
        "$cli" wasm --java-version 25 "$work/app.war" -o "$work/app.wasm"
        size=$(wc -c <"$work/app.wasm")
        printf '%s\t%s\t%s bytes\n' "$variant" "$expr" "$size"
        if [[ $expr == root.item ]]; then baseline=$size; fi
    done
    cost[$variant]=$((size - baseline))
done
for variant in control siblings fields implementations; do
    echo "$variant dynamic lookup: ${cost[$variant]} bytes"
done
# Allow small variation from encoded indices, but not a new dispatch
# branch per sibling. The positive control must actually exercise dispatch.
(( cost[siblings] <= cost[control] + 512 ))
(( cost[fields] <= cost[control] + 512 ))
(( cost[implementations] > cost[siblings] + 512 ))
