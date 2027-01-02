#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp docs/unjw.config.json "$work/"
cd "$work"

printf '{"run": {"args": ["--allow-env","","--allow-dir","","--allow-outgoing",""]}}\n' > grants.json
"$cli" run -- --config grants.json --help > grants-help.txt
for resource in env dir incoming outgoing; do
    grep -Fq -- "--allow-$resource" grants-help.txt
done
for option in --env --dir --net --handler --max-locales --keep-locale; do
    if "$cli" run "$option" "" --help >stdout 2>stderr; then
        echo "accepted obsolete option $option" >&2
        exit 1
    fi
    grep -Fq -- "$option" stderr
done

cat > Probe.java <<'JAVA'
public class Probe {
    public static void main(String[] args) {
        System.out.println(System.getSecurityManager() == null);
        System.out.println(System.getenv("APP_MODE"));
        System.out.println(System.getProperty("app.name"));
        for (String arg : args) System.out.println(arg);
    }
}
JAVA
javac --release 8 -d . Probe.java
jar cfe probe.jar Probe Probe.class
"$cli" --help >usage
grep -q -- '--with-aot-cache' usage
if grep -Eq 'unjw aot |--with-aot([ ]|$)' usage; then exit 1; fi
if "$cli" unknown-command >stdout 2>unknown; then exit 1; fi
if "$cli" aot >stdout 2>stderr; then exit 1; fi
diff -u unknown stderr
if "$cli" wasm --with-aot probe.jar >stdout 2>stderr; then exit 1; fi
if "$cli" wasm --aot-cache-dir cache probe.jar >stdout 2>stderr; then exit 1; fi
grep -q -- '--aot-cache-dir requires --with-aot-cache' stderr
if [[ $(uname -s) == Linux ]]; then
    mkdir -m 700 cache
    "$cli" wasm --with-aot-cache --aot-cache-dir "$work/cache" probe.jar -o cached.wasm > created
    grep -q 'AOT created' created
    "$cli" wasm --with-aot-cache --aot-cache-dir "$work/cache" probe.jar -o cached.wasm > reused
    grep -q 'AOT reused' reused
fi
"$cli" run -- --config unjw.config.json --listen 127.0.0.1:9090 --help > web-help.txt
grep -q -- '--listen' web-help.txt
if grep -Eq -- '--handler|--max-locales' web-help.txt; then exit 1; fi
# A plain Wasm export must run through the embedded engine even if a
# different Wasmtime executable is installed.
mkdir tools
printf '#!/bin/sh\nexit 97\n' > tools/wasmtime
chmod +x tools/wasmtime
printf '\0asm\001\0\0\0\001\005\001\140\0\001\177\003\002\001\0\007\012\001\006answer\0\0\012\006\001\004\0\101\052\013' > plain.wasm
PATH="$PWD/tools:$PATH" "$cli" run --invoke answer plain.wasm > actual
grep -qx 42 actual
# With no Java imports, both component paths must still reach the embedded
# runtime. A CLI component must reject server options before binding.
printf '\0asm\015\0\1\0' > empty.wasm
if PATH="$PWD/tools:$PATH" "$cli" run --invoke missing empty.wasm >stdout 2>stderr; then
    exit 1
fi
grep -Fq 'no component function named missing' stderr
if PATH="$PWD/tools:$PATH" "$cli" run -- --listen=127.0.0.1:invalid --config unjw.config.json empty.wasm >stdout 2>stderr; then
    exit 1
fi
grep -Fq 'server options require a Web deployment' stderr
for option in --listen= --listen --addr; do
    if "$cli" run "$option" --help >stdout 2>stderr; then
        echo "accepted invalid server option $option" >&2
        exit 1
    fi
    grep -Fq -- "${option%=}" stderr
done
if "$cli" run --listen=localhost:8080 --listen localhost:9090 --help >stdout 2>stderr; then
    echo 'accepted duplicate --listen' >&2
    exit 1
fi
grep -q -- '--listen' stderr
for args in "serve --help" "" "probe.jar" "--config unjw.config.json probe.jar" "inspect probe.jar"; do
    read -ra argv <<<"$args"
    if "$cli" "${argv[@]}" >stdout 2>stderr; then
        echo "accepted missing or invalid subcommand: $args" >&2
        exit 1
    fi
    grep -q 'expected a subcommand' stderr
done
test ! -e probe.wasm
for archive in probe.jar probe.war; do
    if "$cli" native "$archive" >stdout 2>stderr; then exit 1; fi
    grep -q 'native requires Wasm input' stderr
done
for action in wasm run; do
    "$cli" "$action" --disable-javax-to-jakarta --help >help.txt
    grep -q -- '--disable-javax-to-jakarta' help.txt
    for option in --javax-to-jakarta --no-javax-to-jakarta; do
        if "$cli" "$action" "$option" --help >stdout 2>stderr; then
            echo "accepted obsolete option $option" >&2
            exit 1
        fi
        grep -Fq -- "$option" stderr
    done
done
"$cli" wasm -- --config=unjw.config.json probe.jar -o probe.wasm
"$cli" run -- --config unjw.config.json probe.wasm -- --config missing.json > actual
printf '%s\n' true local 'Example App' --config missing.json > expected
diff -u expected actual

# A leading marker selects saved arguments. A later marker belongs to Java.
echo '{"run":{"args":["-Dapp.name=saved","probe.wasm"]}}' > unjw.config.json
unset APP_MODE
"$cli" run >actual
printf '%s\n' true null saved >expected
diff -u expected actual
"$cli" run -- -- --config guest >actual
printf '%s\n' true null saved --config guest >expected
diff -u expected actual
"$cli" run probe.wasm -- --config guest >actual
printf '%s\n' true null null --config guest >expected
diff -u expected actual
"$cli" run -- -Dapp.name=extra probe.wasm -- trailing >actual
printf '%s\n' true null extra trailing >expected
diff -u expected actual

cat > unjw.config.json <<'JSON'
{
  "wasm": {"args": ["--output", "default.wasm"]},
  "run": {"args": ["--allow-env", "APP_MODE=file", "-Dapp.name=file", "-Djava.security.manager=default", "-Djava.security.policy=missing.policy", "--listen=127.0.0.1:8080", "--max-accept-languages", "2", "--ipp-uri", "ipp://printer.local/print"]}
}
JSON
"$cli" run -- --config unjw.config.json --max-accept-languages -1 --help > web-help.txt
grep -q -- '--max-accept-languages' web-help.txt
"$cli" run --https-redirect-origin "" --help > web-help.txt
grep -q -- '--https-redirect-origin' web-help.txt
if "$cli" run --https-redirect-origin http://example.org --help >stdout 2>stderr; then
    echo "accepted an HTTP redirect origin" >&2
    exit 1
fi
"$cli" run -- --config unjw.config.json --ipp-uri ipps://printer.example/print --help > web-help.txt
grep -q -- '--ipp-uri' web-help.txt
for count in -2 2147483648 invalid; do
    if "$cli" run --max-accept-languages "$count" --help >stdout 2>stderr; then
        echo "accepted invalid locale limit $count" >&2
        exit 1
    fi
    grep -q -- '--max-accept-languages requires' stderr
done
# A CLI application cannot use server options.
sed -i 's/, "--listen=127.0.0.1:8080".*]/]/' unjw.config.json
"$cli" --config unjw.config.json wasm -- probe.jar -o override.wasm
test -s override.wasm
test ! -e default.wasm
printf '%s\n' true cli 'CLI name' > expected
for release in 8 11 17 21 25; do
    "$cli" --config unjw.config.json run -- --java-version "$release" --allow-dir "" --allow-outgoing "" --allow-env APP_MODE=cli '-Dapp.name=CLI name' probe.jar > actual
    diff -u expected actual
done

reject() {
    if "$cli" "$@" >stdout 2>stderr; then
        echo "unexpected success: $*" >&2
        exit 1
    fi
    grep -q 'unjw.config.json' stderr
}
for invalid in '{"run":[]}' '{"build":[]}' '[]'  '{"inspect":[]}' '{"sandbox":{}}' '{"run": {"args": ["--config","other"]}}' '{"run": {"args": ["--"]}}' '{"run": {"args": ["bad.txt"]}}' '{"run": {"args": ["--allow-env"]}}' '{"run": {"args": []},"run": {"args": []}}' '{"run": {"args": [1]}}' '{"wasm": {"args": ["--listen","localhost"]}}'; do
    echo "$invalid" > unjw.config.json
    reject run -- --config unjw.config.json --help
done
echo '{"run":{"args":["--handler","status"]}}' > unjw.config.json
reject run -- --config unjw.config.json --help
grep -Fq -- '--handler' stderr
"$cli" run --help | grep -q -- '--config'
echo '{"serve":[]}' > unjw.config.json
reject run -- --config unjw.config.json --help
echo "CLI configuration checks passed"
