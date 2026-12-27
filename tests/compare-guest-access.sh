#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=target/debug/unjw
work=$(mktemp -d)
trap 'if [[ -n ${pid:-} ]]; then kill "$pid" 2>/dev/null || :; fi; rm -rf "$work"' EXIT
for option in --env --dir --net --allow-net --allow-network --allow-incomming; do
    if "$cli" run "$option" "" 2>"$work/error"; then
        echo "Unexpectedly accepted run $option" >&2
        exit 1
    fi
    grep -Fq "unknown run option $option" "$work/error" || { cat "$work/error" >&2; exit 1; }
done
javac --release 17 -d "$work/classes" tests/fixtures/GuestAccessProbe.java
jar cfe "$work/app.jar" GuestAccessProbe -C "$work/classes" .
"$cli" compile "$work/app.jar" -o "$work/app.wasm"
mkdir "$work/data" "$work/second"
echo hidden >"$work/secret"
ln -s ../secret "$work/data/outside"
printf visible >"$work/data/input"
printf second >"$work/second/input"
python3 -u - "$work" <<'PY' &
import http.server, pathlib, sys, threading
root = pathlib.Path(sys.argv[1])
class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        with (root/'hits').open('a') as hits:
            print(self.path, self.server.server_port, file=hits)
        self.send_response(200)
        self.send_header("Content-Length", "0")
        self.end_headers()
servers = [http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler) for i in range(3)]
for server in servers:
    threading.Thread(target=server.serve_forever).start()
(root/'ports').write_text(' '.join(str(s.server_port) for s in servers)+'\n')
PY
pid=$!
for i in {1..100}; do [[ -s $work/ports ]] && break; sleep .05; done
read -r first second third <"$work/ports"
export HOST_ONLY=private SHARED=shared
unset GUEST_ONLY
probe() {
    local mode=$1
    shift
    "$cli" run "$@" "$work/app.wasm" -- "$mode" "$work/secret" "$first" "$second" "$third"
}
probe denied --allow-env "" --allow-dir "" --allow-incoming "" --allow-outgoing ""
probe netOnly --allow-incoming "" --allow-outgoing ""
[[ ! -e $work/hits ]]
probe listed --allow-env HOST_ONLY --allow-env "" --allow-env SHARED --allow-env GUEST_ONLY=visible \
    --allow-dir "$work::/data" --allow-dir "" --allow-dir "$work/data::/data" --allow-dir "$work/second::/other" \
    --allow-incoming "" --allow-outgoing 127.0.0.0/8 --allow-outgoing "" --allow-outgoing "localhost:$first" --allow-outgoing "127.0.0.1:$second"
probe full
printf '/listed %s\n/full %s\n/full %s\n' "$second" "$second" "$third" >"$work/expected"
diff -u "$work/expected" "$work/hits"
echo 'PASS GuestAccessProbe'
