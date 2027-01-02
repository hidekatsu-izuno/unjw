#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export LC_ALL=C.UTF-8
cli=target/debug/unjw
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    if (( version >= 21 )); then
        sed '/write(System.err);/a\        System.out.println(System.out.charset().name()); System.err.println(System.err.charset().name()); System.out.println(new PrintStream(System.err).charset().name());' tests/fixtures/ConsoleEncodingProbe.java >"$work/ConsoleEncodingProbe.java"
    else
        cp tests/fixtures/ConsoleEncodingProbe.java "$work/"
    fi
    javac --release "$version" -Xlint:-options -encoding UTF-8 -d "$work/classes" "$work/ConsoleEncodingProbe.java"
    jar cfe "$work/app.jar" ConsoleEncodingProbe -C "$work/classes" .
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    for mode in default latin1 split legacy bom precedence invalid; do
        opts=()
        case $mode in
            latin1) opts=(-Dfile.encoding=ISO-8859-1) ;;
            split) opts=(-Dstdout.encoding=UTF-16BE -Dstderr.encoding=US-ASCII) ;;
            legacy) opts=(-Dsun.stdout.encoding=ISO-8859-1 -Dsun.stderr.encoding=US-ASCII) ;;
            precedence) opts=(-Dsun.stdout.encoding=ISO-8859-1 -Dstdout.encoding=UTF-16BE) ;;
            invalid) opts=(-Dfile.encoding=ISO-8859-1 -Dsun.stdout.encoding=noSuch) ;;
            bom) opts=(-Dsun.stdout.encoding=UTF-16 -Dsun.stderr.encoding=UTF-16LE) ;;
        esac
        "$java" "${opts[@]}" -jar "$work/app.jar" >"$work/ref" 2>"$work/referr"
        "$cli" run "${opts[@]}" "$work/app.wasm" >"$work/out" 2>"$work/err" || { cat "$work/err"; exit 1; }
        for pair in 'ref out' 'referr err'; do
            read -r expected actual <<<"$pair"
            if ! cmp "$work/$expected" "$work/$actual"; then
                echo "FAIL $mode Java $version $pair"
                od -An -tx1 "$work/$expected"
                od -An -tx1 "$work/$actual"
                exit 1
            fi
        done
        echo "PASS console encoding ($mode, Java $version)"
    done
done
