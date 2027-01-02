#!/usr/bin/env bash
# Compile and move each native image, then run it without its inputs or a cache.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
group_fixture=$PWD/tests/fixtures/NativeGroups.java
work=$(mktemp -d)
pid=
cleanup() {
    if [[ -n $pid ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" || true; fi
    rm -rf "$work"
}
trap cleanup EXIT
mkdir "$work/bin" "$work/classes"
export XDG_CACHE_HOME="$work/cache"

reject() {
    if "$cli" "$@" >"$work/rejection" 2>&1; then
        echo "unexpected success: $*" >&2
        exit 1
    fi
}
cd "$work"
mode=${1:-all}
case $mode in
    all|jar|init|hello|input|reflect|war|tcp|listener|classfile|xml|digest|time|locale|regex|tools|awt|file|zip|jdbc|icc|base64|midi|sampled) ;;
    *) echo "usage: $0 [all|jar|init|hello|input|reflect|war|tcp|listener|classfile|xml|digest|time|locale|regex|tools|awt|file|zip|jdbc|icc|base64|midi|sampled]" >&2; exit 2 ;;
esac
build_command() {
    local host=$1
    local source=$2
    shift 2
    "$cli" wasm --java-version "${java_release:-17}" "$source"
    "$cli" native "${source%.jar}.wasm" "$@" 2>build.log || { cat build.log >&2; exit 1; }
    cat build.log >&2
    grep -Fq ", $host host" build.log
}

case "$mode" in
    tcp|listener|classfile|xml|digest|time|locale|regex|tools|awt|file|zip|jdbc|icc|base64|sampled|midi)
        probe=Native${mode^}
        if [[ $mode == classfile ]]; then
            java_release=25
            javac --release 25 -d classes "$(dirname "$group_fixture")/NativeClassfile.java"
            cp classes/NativeClassfile.class classes/sample.bin
            jar cfe probe.jar "$probe" -C classes "$probe.class" -C classes sample.bin
        else
            javac --release 17 -d classes "$group_fixture"
            jar cfe probe.jar "$probe" -C classes "$probe.class"
        fi
        java -Djava.awt.headless=true -jar probe.jar >expected
        build_command archive probe.jar
        "$cli" run probe.wasm >actual
        cmp expected actual
        mv probe bin/
        mv probe.jar hidden.jar
        mv probe.wasm hidden.wasm
        (cd bin && XDG_CACHE_HOME="$PWD/empty" ./probe) >actual
        cmp expected actual
        echo "PASS $probe (CLI and native)"
        exit 0 ;;
esac

if [[ $mode == all || $mode == jar || $mode == init || $mode == hello ]]; then
    cat >Hello.java <<'JAVA'
public class Hello {
    public static void main(String[] args) {
        System.out.println("Hello " + args[0]);
        if (args.length > 1) System.exit(37);
    }
}
JAVA
    javac --release 17 -d classes Hello.java
    jar cfe hello.jar Hello -C classes Hello.class
    reject wasm --keep-class 'bad..name' hello.jar
    grep -q 'invalid --keep-class' rejection
    reject wasm --keep-class 'missing.**' hello.jar
    grep -q 'no matching class' rejection
    reject native --split-jar '*' hello.jar
    reject native hello.jar
    build_command archive hello.jar
    mv hello bin/
    mv hello.jar hidden.jar
    (
        cd bin
        [[ $(./hello 'unjw') == 'Hello unjw' ]]
        [[ $(./hello --test) == 'Hello --test' ]]
        status=0
        ./hello x y >../result || status=$?
        [[ $status == 37 ]]
    )
    test ! -e "$XDG_CACHE_HOME/unjw/aot"
    stat -c 'PASS %n %s bytes' bin/hello
fi

# System.in is an archive import, but its implementation reads WASI stdin.
if [[ $mode == all || $mode == jar || $mode == init || $mode == input ]]; then
    cat >Input.java <<'JAVA'
public class Input {
    public static void main(String[] args) throws Exception {
        System.out.println(System.in.read());
        System.out.println(System.in.read());
    }
}
JAVA
    javac --release 17 -d classes Input.java
    jar cfe input.jar Input -C classes Input.class
    build_command system input.jar -o bin/input
    mv input.jar hidden-input.jar
    printf A | bin/input >actual
    printf '%s\n' 65 -1 >expected
    diff -u expected actual
    test ! -e "$XDG_CACHE_HOME/unjw/aot"
    stat -c 'PASS %n %s bytes' bin/input
fi

if [[ $mode == all || $mode == jar || $mode == reflect ]]; then
    cat >Reflect.java <<'JAVA'
public class Reflect {
    public static void main(String[] args) throws Exception {
        for (String name : args) {
            try {
                Class<?> type = Class.forName(name);
                Object value = type.getConstructor().newInstance();
                System.out.println(type.getMethod("label").invoke(value));
            } catch (ClassNotFoundException expected) {
                System.out.println("absent");
            }
        }
    }
}
JAVA
    for spec in sample.plugins.First sample.plugins.more.Second sample.Exact sample.other.Skip; do
        name=${spec##*.}
        echo "package ${spec%.*}; public class $name { public String label() { return \"$name\"; } }" >"$name.java"
    done
    javac --release 17 -d classes Reflect.java First.java Second.java Exact.java Skip.java
    jar cfe reflect.jar Reflect -C classes Reflect.class -C classes sample
    echo '{"wasm": {"args": ["--java-version","17","--keep-class","sample.plugins.**"]}}' >config.json
    "$cli" wasm -- --config config.json --keep-class sample.Exact reflect.jar
    "$cli" native reflect.wasm -o inspect-classes
    mv inspect-classes bin/
    mv reflect.jar hidden-reflect.jar
    (
        cd bin
        ./inspect-classes sample.plugins.First sample.plugins.more.Second sample.Exact sample.other.Skip
    ) >actual
    printf 'First\nSecond\nExact\nabsent\n' >expected
    diff -u expected actual
    test ! -e "$XDG_CACHE_HOME/unjw/aot"
    stat -c 'PASS %n %s bytes' bin/inspect-classes
fi

if [[ $mode == all || $mode == war ]]; then
    repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
    api="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
    mkdir -p app/WEB-INF/classes
    cat >Endpoint.java <<'JAVA'
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.*;
@WebServlet("/hello")
public class Endpoint extends HttpServlet {
    protected void doGet(HttpServletRequest req, HttpServletResponse res) throws java.io.IOException {
        res.getWriter().write("Hello");
    }
}
JAVA
    javac --release 17 -cp "$api" -d app/WEB-INF/classes Endpoint.java
    echo 'from WAR' >app/test.txt
    jar cf server.war -C app .
    reject native server.war
    "$cli" wasm --java-version 17 server.war
    "$cli" native server.wasm -o web
    mv web bin/
    mv server.war hidden-server.war
    cd bin
    ./web --listen 127.0.0.1:0 --context-path /test >../log 2>&1 &
    pid=$!
    for ((i=0; i<300; i++)); do
        url=$(sed -n 's|.*Serving HTTP on \(http://127\.0\.0\.1:[0-9]*/\).*|\1|p' ../log)
        if [[ -n $url ]]; then break; fi
        kill -0 "$pid" 2>/dev/null || break
        sleep 0.1
    done
    if [[ -z $url ]]; then cat ../log >&2; exit 1; fi
    [[ $(curl --noproxy '*' -fsS --max-time 10 "${url}test/hello") == Hello ]]
    [[ $(curl --noproxy '*' -fsS --max-time 10 "${url}test/test.txt") == 'from WAR' ]]
    kill "$pid"
    wait "$pid" || true
    pid=
    test ! -e "$XDG_CACHE_HOME/unjw/aot"
    stat -c 'PASS %n %s bytes' web
fi
