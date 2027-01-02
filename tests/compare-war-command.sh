#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
cat >"$work/Main.java" <<'JAVA'
public class Main {
    static { System.out.println("initialized"); }
    public static void main(String[] args) {
        for (String arg : args) System.out.println("[" + arg + "]");
    }
}
JAVA
classes="$work/web/WEB-INF/classes"
javac --release 17 -d "$classes" "$work/Main.java"
jar cfe "$work/app.war" Main -C "$work/web" .
args=('two words' '' --command 日本語)
java -cp "$classes" Main "${args[@]}" >"$work/expected"
printf '{"wasm": {"args": ["--command"]},"run": {"args": ["--command"]}}\n' >"$work/config.json"
"$cli" --config "$work/config.json" run -- "$work/app.war" -- "${args[@]}" >"$work/direct"
diff -u "$work/expected" "$work/direct"
"$cli" --config "$work/config.json" wasm -- "$work/app.war" -o "$work/command.wasm"
if [[ $(uname -s) == Linux ]]; then
    "$cli" wasm --with-aot-cache --aot-cache-dir "$work/cache" "$work/app.war" -o "$work/web.wasm" >"$work/cache-log"
    grep -Fq "AOT cache $work/cache/" "$work/cache-log"
else
    "$cli" wasm "$work/app.war" -o "$work/web.wasm"
fi
# Sending a guest argument to a web artifact exits before binding a socket.
reject() {
    local message=$1
    shift
    if "$cli" "$@" >"$work/log" 2>&1; then
        echo "Unexpected success $*" >&2
        exit 1
    fi
    grep -F -- "$message" "$work/log" >/dev/null || { cat "$work/log" >&2; exit 1; }
}
reject 'Web deployments do not accept' run "$work/web.wasm" -- unexpected
reject '--command requires' run --command "$work/command.wasm"
reject '--command cannot be combined' wasm --command --servlet Main "$work/app.war"
reject '--command cannot be combined' wasm --command --entry 'Main.f()I' "$work/app.war"
reject '--command cannot be combined' wasm --command --web "$work/app.war"
reject '--wasi-http-component requires' wasm --command --wasi-http-component "$work/app.war"
jar cf "$work/no-main.war" -C "$work/web" .
reject 'archive has no Main-Class' wasm --command "$work/no-main.war"
mv "$work/app.war" "$work/saved"
"$cli" run "$work/command.wasm" -- "${args[@]}" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo 'PASS WAR command and default Servlet selection'
