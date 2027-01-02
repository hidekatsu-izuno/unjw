#!/usr/bin/env bash
# JAR deployment requires Main-Class before compilation, including --entry.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat > "$work/Main.java" <<'JAVA'
public class Main {
    public static int twice(int i) { return i * 2; }
    public static void main(String[] args) { System.out.println(args[0]); }
}
JAVA
mkdir "$work/demo"
sed '1i package demo;' "$work/Main.java" >"$work/demo/Main.java"
javac --release 8 -Xlint:-options -d "$work" "$work/Main.java" "$work/demo/Main.java"
mkdir -p "$work/BOOT-INF/classes"
cp "$work/Main.class" "$work/BOOT-INF/classes/"

reject() {
    if "$cli" "$@" >"$work/out" 2>"$work/err"; then
        echo "unexpected success for $case_name ($*)" >&2
        exit 1
    fi
    grep -Fq 'Main-Class' "$work/err" || { cat "$work/err" >&2; exit 1; }
    [[ ! -s $work/out && ! -e $work/app.wasm ]]
}

for case_name in absent missing blank agent boot; do
    input="$work/test $case_name.jar"
    case $case_name in
        absent) jar cMf "$input" -C "$work" Main.class ;;
        missing) jar cf "$input" -C "$work" Main.class ;;
        blank|agent|boot)
            case $case_name in
                blank) printf 'Main-Class:   \n' ;;
                agent) printf 'Launcher-Agent-Class: MissingAgent\n' ;;
                boot) printf 'Start-Class: Main\n' ;;
            esac >"$work/manifest"
            if [[ $case_name == boot ]]; then
                jar cfm "$input" "$work/manifest" -C "$work" BOOT-INF
            else
                jar cfm "$input" "$work/manifest" -C "$work" Main.class
            fi
            ;;
    esac
    reject wasm --java-version "$version" "$input" -o "$work/app.wasm"
    reject wasm --java-version "$version" --entry 'Main.twice(I)I' "$input" -o "$work/app.wasm"
    reject run --java-version "$version" "$input" -- argument
    echo "PASS rejected $case_name (Java $version)"
done

# A rejected input must leave an existing artifact intact.
printf 'keep this file\n' >"$work/app.wasm"
if "$cli" wasm "$input" -o "$work/app.wasm" 2>"$work/err"; then exit 1; fi
printf 'keep this file\n' | cmp - "$work/app.wasm"

for name in Main demo.Main demo/Main; do
    printf 'Main-Class:  %s  \n' "$name" >"$work/manifest"
    jar cfm "$work/valid.jar" "$work/manifest" -C "$work" "${name//.//}.class"
    "$java" -jar "$work/valid.jar" argument >"$work/expected"
    "$cli" run --java-version "$version" "$work/valid.jar" -- argument >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    "$cli" wasm --java-version "$version" "$work/valid.jar" -o "$work/app.wasm"
    mv "$work/valid.jar" "$work/original.jar"
    "$cli" run "$work/app.wasm" -- argument >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS trimmed Main-Class $name (Java $version)"
done
