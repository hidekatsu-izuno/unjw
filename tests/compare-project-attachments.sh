#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli="$PWD/target/debug/unjw"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p src/main/java/demo src/main/resources
cat >src/main/java/demo/Library.java <<'JAVA'
package demo;
/** Project documentation marker. */
public class Library {
    /** Public constructor. */
    public Library() {}
}
JAVA
echo 'private' >src/main/java/demo/ignored.txt
echo 'ordinary resource' >src/main/resources/data.txt
for mode in sources javadoc combined default; do
    cat >unjw.config.json <<JSON
{"project":{"name":"sample"},"compile": {"args": ["--release","17"]},"build":{"outputDir":"$mode"}}
JSON
    flags=()
    case $mode in
        sources) flags+=(--with-sources) ;;
        javadoc) flags+=(--with-javadoc) ;;
        combined) flags+=(--with-sources --with-javadoc) ;;
    esac
    "$cli" jar --offline "${flags[@]}"
    jar tf "$mode/sample.jar" >entries
    grep -qx 'demo/Library.class' entries
    grep -qx data.txt entries
    if grep -Eq '\.(java|html)$' entries; then exit 1; fi
    test ! -e "$mode/sample.wasm"
    sources="$mode/sample-sources.jar"
    docs="$mode/sample-javadoc.jar"
    if [[ $mode == sources || $mode == combined ]]; then
        jar tf "$sources" >entries
        grep -qx 'demo/Library.java' entries
        if grep -Eq 'ignored.txt|\.class$|data.txt' entries; then exit 1; fi
        (cd "$mode" && jar xf sample-sources.jar demo/Library.java)
        cmp src/main/java/demo/Library.java "$mode/demo/Library.java"
    else
        test ! -e "$sources"
    fi
    if [[ $mode == javadoc || $mode == combined ]]; then
        jar tf "$docs" >entries
        grep -qx 'index.html' entries
        grep -qx 'demo/Library.html' entries
        if grep -Eq '\.(java|class)$|data.txt' entries; then exit 1; fi
        (cd "$mode" && jar xf sample-javadoc.jar demo/Library.html)
        grep -q 'Project documentation marker' "$mode/demo/Library.html"
    else
        test ! -e "$docs"
    fi
    echo "PASS attachments $mode"
done
