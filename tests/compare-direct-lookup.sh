#!/usr/bin/env bash
# Build both versions with the same CLI. For a scoped member lookup a wrapper
# should cost little. Other probes deliberately defeat direct lookup.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probe=${1:-DirectLookupProbe}
for variant in direct control; do
    dir="$work/$variant"
    mkdir -p "$dir/classes"
    if [[ $probe == MemberLookupWrapperProbe && $variant == direct ]]; then
        sed -e 's/= staticHandle(/= MethodHandles.lookup().findStatic(/g' \
            -e 's/= virtual(/= MethodHandles.lookup().findVirtual(/g' \
            -e 's/^            virtual(/            MethodHandles.lookup().findVirtual(/' \
            -e 's/^            staticHandle(/            MethodHandles.lookup().findStatic(/' \
            "tests/fixtures/$probe.java" > "$dir/$probe.java"
        grep -Fq 'inherited = MethodHandles.lookup().findStatic(' "$dir/$probe.java"
    elif [[ $probe == ConstructorHandleProbe && $variant == direct ]]; then
        sed 's/= dynamic(ConstructorHandleProbe.class/= lookup.findConstructor(ConstructorHandleProbe.class/' \
            "tests/fixtures/$probe.java" > "$dir/$probe.java"
        grep -Fq 'own = lookup.findConstructor(ConstructorHandleProbe.class' "$dir/$probe.java"
    elif [[ $variant == direct || $probe == ConstructorHandleProbe || $probe == MemberLookupWrapperProbe ]]; then
        cp "tests/fixtures/$probe.java" "$dir/"
    else
        sed -e 's/MethodHandles.lookup()/lookupHere()/g' \
            -e '/class DirectLookup.*Probe .*{/a\    private static MethodHandles.Lookup lookupHere() { return MethodHandles.lookup(); }' \
            "tests/fixtures/$probe.java" > "$dir/$probe.java"
    fi
    javac --release 8 -Xlint:-options -d "$dir/classes" "$dir/$probe.java"
    if [[ $probe == DirectLookupMissingProbe ]]; then
        # Omit the dependency so the class literal must fail before argument().
        jar cfe "$dir/app.jar" "$probe" -C "$dir/classes" "$probe.class"
    else
        jar cfe "$dir/app.jar" "$probe" -C "$dir/classes" .
    fi
    "$java" -jar "$dir/app.jar" > "$dir/reference"
    "$cli" wasm --java-version "$release" "$dir/app.jar" -o "$dir/app.wasm"
    if [[ $probe == ConstructorHandleProbe || $probe == MemberLookupWrapperProbe ]]; then
        # An unscoped search pulls in tens of MiB. Fail before asking the
        # runtime to compile that much unrelated code.
        size=$(wc -c < "$dir/app.wasm")
        if (( size >= 8 * 1024 * 1024 )); then
            echo "$probe ($variant) generated $size bytes" >&2
            exit 1
        fi
    fi
    "$cli" run "$dir/app.wasm" > "$dir/actual"
    diff -u "$dir/reference" "$dir/actual"
done
diff -u "$work/control/actual" "$work/direct/actual"
if [[ $probe == DirectLookupMissingProbe ]]; then
    printf '%s\n' before java.lang.NoClassDefFoundError 'after lookup' > "$work/expected"
    head -3 "$work/direct/actual" | diff -u "$work/expected" -
    echo "PASS $probe (Java $release)"
    exit 0
fi
direct=$(wc -c < "$work/direct/app.wasm")
control=$(wc -c < "$work/control/app.wasm")
echo "Java $release, direct $direct bytes, control $control bytes"
if [[ $probe == ConstructorHandleProbe || $probe == MemberLookupWrapperProbe ]]; then
    test "$control" -lt "$((direct + 4096))"
    exit 0
fi
# The helper alone adds a few hundred bytes even without optimization.
# Require a difference large enough to distinguish that from removing lookup.
test "$((direct + 1024))" -lt "$control"
