#!/usr/bin/env bash
# Replace the functional and marker interfaces after compiling the lambda sites.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
compile() {
    echo "package evolution; $1" >"$work/Contract.java"
    shift
    javac --release 8 -Xlint:-options -d "$work/classes" "$work/Contract.java" "$@"
}
compare_jar() {
    jar cfe "$work/app.jar" "evolution.$1" -C "$work/$2" .
    "$java" -jar "$work/app.jar" >"$work/reference"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/removed.jar"
    "$cli" run "$work/app.wasm" >"$work/actual"
    if [[ $3 == sealed ]]; then
        # Hidden class identities contain a VM-specific allocation address.
        sed -Ei 's/(\$\$Lambda)(\$[0-9]+)?([+/])0x[0-9a-f]+/\1\30xID/g' "$work/reference" "$work/actual"
    fi
    diff -u "$work/reference" "$work/actual"
    echo "PASS $1 $3 (Java $version)"
}
compare() {
    compile "$2"
    compare_jar LambdaEvolutionProbe classes "$1"
}
if [[ ${1:-} == --bridge ]]; then
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/LambdaBridgeProbe.java
    compare_jar LambdaBridgeProbe classes covariant
    exit 0
fi
compile 'interface Contract { String value(); } interface Tag {}' tests/fixtures/LambdaEvolutionProbe.java
compare class 'class Contract { public String value() { return "class"; } } class Tag {}'
compare removed 'interface Contract { int other(); } interface Tag {}'
compare static 'interface Contract { static String value() { return "static"; } } interface Tag {}'
compare default 'interface Contract { default String value() { return "default"; } } interface Tag {}'

if (( version >= 17 )); then
    cat >"$work/Contract.java" <<'JAVA'
package evolution;
sealed interface Contract permits Impl { String value(); }
sealed interface Tag permits Impl {}
final class Impl implements Contract, Tag {
    public String value() { return "allowed"; }
}
JAVA
    javac --release 17 -d "$work/classes" "$work/Contract.java"
    compare_jar LambdaEvolutionProbe classes sealed
fi

# Keep all member descriptors intact while removing the receiver's supertypes.
mkdir "$work/hierarchy"
echo 'package evolution; class Child extends Parent {}' >"$work/Child.java"
javac --release 8 -Xlint:-options -d "$work/hierarchy" "$work/Child.java" \
    tests/fixtures/LambdaHierarchyProbe.java
for mode in original replaced; do
    if [[ $mode == replaced ]]; then
        echo 'package evolution; class Child {}' >"$work/Child.java"
        javac --release 8 -Xlint:-options -d "$work/hierarchy" "$work/Child.java"
    fi
    compare_jar LambdaHierarchyProbe hierarchy "$mode"
done
