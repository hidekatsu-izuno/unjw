#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
reference=""
case "${1:-}" in
    --jersey)
        mvn -o -q -B -f tests/rest/pom.xml org.apache.maven.plugins:maven-dependency-plugin:3.8.1:build-classpath -Dmdep.outputFile="$work/classpath"
        reference="$work:$(cat "$work/classpath")"
        javac --release 17 -cp "$reference" -d "$work" tests/rest/{Api,Reference}.java
        ;;
    "") ;;
    *) echo "Usage: $0 [--jersey]" >&2; exit 2 ;;
esac
compile_war() {
    local classes="$work/$2/WEB-INF/classes"
    mkdir -p "$classes"
    javac --release 17 -cp "$api" -d "$classes" "$1"
    if [[ -z $reference ]]; then
        jar cf "$work/app.war" -C "$work/$2" .
    fi
}
prepare() {
    compile_war "$1" "$2"
    if [[ -z $reference ]]; then
        "$cli" wasm --java-version 25 "$work/app.war" -o "$work/$2.wasm"
    fi
}
if [[ -z $reference ]]; then
    sed 's/return Set.of(Visible.class, Selected.class, ClientOnly.class);/return Boolean.getBoolean("hidden") ? Set.of(Hidden.class) : Set.of(Visible.class);/' tests/rest/SelectedApi.java > "$work/SelectedApi.java"
    compile_war "$work/SelectedApi.java" unsupported
    if "$cli" wasm "$work/app.war" -o "$work/unsupported.wasm" >"$work/log" 2>&1; then
        echo "Dynamic registration must never fall back to annotation discovery" >&2
        exit 1
    fi
    grep -F "requires runtime resource selection" "$work/log"
fi
prepare tests/rest/DynamicApi.java dynamic
prepare tests/rest/SelectedApi.java selected
sed -e 's/@Path("visible")/@Path("shared")/' -e 's/@Path("hidden")/@Path("shared")/' \
    -e '/public static class Visible {/a\        @GET @Path("media") @Produces("text/plain") public String text() { return "visible"; }' \
    -e '/public static class Hidden {/a\        @GET @Path("media") @Produces("text/html") public String html() { return "hidden"; }' \
    tests/rest/DynamicApi.java > "$work/DynamicApi.java"
prepare "$work/DynamicApi.java" shared
prepare tests/rest/SingletonApi.java singleton
python3 - "$cli" "$work" "$reference" <<'PY'
import http.client, os, re, subprocess, sys, tempfile, time
cli, work, reference = sys.argv[1:]
classes = {"selected": "SelectedApi", "dynamic": "DynamicApi", "shared": "DynamicApi", "singleton": "SingletonApi"}
def command(app, options):
    if reference:
        return ["java", *options, "-cp", f"{work}/{app}/WEB-INF/classes:{reference}", "Reference", "example." + classes[app]]
    return [cli, "run", "--listen", "127.0.0.1:0", "-DcheckOnce=true", *options, f"{work}/{app}.wasm"]

def check(app, options, cases):
    with tempfile.TemporaryFile() as log:
        proc = subprocess.Popen(command(app, options), stdout=log, stderr=subprocess.STDOUT)
        try:
            deadline = time.monotonic() + 240
            while proc.poll() is None and time.monotonic() < deadline:
                match = re.search(rb"Serving HTTP on http://127.0.0.1:(\d+)/", os.pread(log.fileno(), log.tell(), 0))
                if match:
                    break
                time.sleep(.1)
            else:
                raise AssertionError(os.pread(log.fileno(), log.tell(), 0)[-2000:])
            for verb, path, status, body, *accept in cases:
                connection = http.client.HTTPConnection("127.0.0.1", int(match[1]), timeout=15)
                try:
                    connection.request(verb, "/api/" + path, headers={"Accept": accept[0]} if accept else {})
                    response = connection.getresponse()
                    actual = response.read()
                    assert response.status == status and (body is None or body == actual), (path, response.status, actual)
                    print("PASS selected REST Application", options, verb, path, status)
                finally:
                    connection.close()
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait()
hidden = ("GET", "hidden", 200, b"must not be published")
visible = ("GET", "visible?n=41", 200, b"41")
denied = ("GET", "hidden", 404, None)
check("selected", [], [denied, ("GET", "visible?n=41", 200, b"42")])
check("dynamic", [], [denied, ("OPTIONS", "hidden", 404, None), visible])
check("dynamic", ["-Dhidden=true"], [hidden, ("GET", "visible?n=41", 404, None)])
if not reference:  # Automatic WAR discovery needs a Servlet container.
    check("dynamic", ["-Ddiscover=true"], [hidden, visible])
text = ("GET", "shared/media", 200, b"visible", "text/plain")
html = ("GET", "shared/media", 200, b"hidden", "text/html")
check("shared", [], [("GET", "shared?n=42", 200, b"42"), text,
                        ("GET", "shared/media", 406, None, "text/html")])
check("shared", ["-Dhidden=true"], [("GET", "shared", 200, hidden[3]), html,
                                       ("GET", "shared/media", 406, None, "text/plain")])
for options, second in [([], b"2"), (["-Dfresh=true"], b"1")]:
    check("singleton", options, [("GET", "counter", 200, b"41"), ("GET", "counter/read", 200, b"41"),
                                 ("GET", "counter", 200, b"42"), ("GET", "absent", 404, None),
                                 ("GET", "flexible", 200, b"1"), ("GET", "flexible", 200, second)])
if reference:
    sys.exit(0)
for app, option in [("dynamic", "unknown"), ("shared", "conflict"), ("singleton", "duplicate")]:
    failed = subprocess.run(command(app, ["-D" + option + "=true"]), capture_output=True, timeout=240)
    output = failed.stdout + failed.stderr
    assert failed.returncode > 0 and b"Serving HTTP on" not in output, output[-2000:]
    print("PASS REST registration rejected", option, output[-300:])
PY
