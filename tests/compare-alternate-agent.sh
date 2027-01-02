#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release "$version" -d "$work/classes" tests/fixtures/AlternateAgentLoader.java
printf 'Main-Class: Entry\nLauncher-Agent-Class: Agent\n' >"$work/manifest"
option=-Djava.system.class.loader=AlternateAgentLoader
for mode in two one private missing throwing; do
    case "$mode" in
        two) method='
            public static void agentmain(String args) { throw new AssertionError("wrong overload"); }
            public static int agentmain(String args, Instrumentation inst) {
                System.out.println(args.isEmpty());
                System.out.println(inst.isRedefineClassesSupported());
                boolean found = false;
                for (Class<?> type : inst.getAllLoadedClasses()) if (type == Agent.class) found = true;
                System.out.println("agent loaded " + found);
                System.setProperty("agent.value", "two");
                return 42;
            }' ;;
        one) method='public static void agentmain(String args) { System.setProperty("agent.value", "one"); }' ;;
        private) method='public static void agentmain(String args) {} private static void agentmain(String args, Instrumentation inst) {}'
                 error='java.lang.IllegalAccessException: method Agent.agentmain must be declared public' ;;
        missing) method='public static void agentmain() {}'
                 error='java.lang.NoSuchMethodException: Agent.agentmain(java.lang.String,java.lang.instrument.Instrumentation)' ;;
        throwing) method='public static void agentmain(String args) { throw new IllegalStateException("agent failed"); }'
                  error='java.lang.IllegalStateException: agent failed' ;;
    esac
    cat >"$work/Agent.java" <<JAVA
import java.lang.instrument.Instrumentation;
class Agent {
    static {
        System.out.println("agent initialized");
        System.out.println(Agent.class.getClassLoader() == ClassLoader.getSystemClassLoader());
        System.out.println(Agent.class.getClassLoader() == Thread.currentThread().getContextClassLoader());
    }
    $method
}
JAVA
    javac --release "$version" -d "$work/alternate" "$work/Agent.java"
    cp "$work/alternate/Agent.class" "$work/classes/agent.bin"
    # The single-argument agent has no linked definition at all.
    if [[ $mode == one ]]; then mv "$work/classes/Agent.class" "$work/linked.class"; fi
    jar cfm "$work/app.jar" "$work/manifest" -C "$work/classes" .
    if [[ $mode == one ]]; then mv "$work/linked.class" "$work/classes/Agent.class"; fi
    expected=0 actual=0
    "$java" -Xshare:off "$option" -jar "$work/app.jar" tail >"$work/ref" 2>"$work/ref.err" || expected=$?
    "$cli" wasm --java-version "$version" "$option" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/$mode.jar"
    "$cli" run "$work/app.wasm" -- tail >"$work/out" 2>"$work/out.err" || actual=$?
    if [[ $mode == one || $mode == two ]]; then
        diff -u "$work/ref.err" "$work/out.err"
        [[ $expected == 0 ]]
    else
        [[ $expected != 0 ]]
        for file in "$work/ref.err" "$work/out.err"; do
            grep -Fq "$error" "$file" || { cat "$file"; exit 1; }
        done
    fi
    diff -u "$work/ref" "$work/out"
    [[ $actual == "$expected" ]]
    echo "PASS alternate agent $mode (Java $version)"
done
