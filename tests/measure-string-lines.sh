#!/usr/bin/env bash
# Peak RSS for a short-circuit read of a large String on Linux.
set -euo pipefail
runtime=${UNJW_CLI:-target/debug/unjw}
if (( $# == 0 )); then set -- "$runtime"; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/First.java" <<'JAVA'
public class First {
    public static void main(String[] args) {
        String input = "abcdefg\r\n".repeat(262144);
        System.out.println(input.lines().findFirst().get());
    }
}
JAVA
javac --release 11 -d "$work" "$work/First.java"
jar cfe "$work/app.jar" First -C "$work" First.class
"${UNJW_REFERENCE_JAVA:-java}" -jar "$work/app.jar" >"$work/reference"
i=0
for compiler in "$@"; do
    file="$work/$i.wasm"
    "$compiler" wasm --java-version 25 "$work/app.jar" -o "$file"
    "$runtime" run "$file" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    i=$((i+1))
done
for pass in 0 1 2; do
    for ((n=0; n<$#; n++)); do
        if ((pass % 2)); then i=$(($#-n-1)); else i=$n; fi
        index=$((i+1))
        /usr/bin/time -f '%M' -o "$work/rss" "$runtime" run "$work/$i.wasm" >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        printf '%s\t%s KiB\n' "${!index}" "$(cat "$work/rss")"
    done
done
