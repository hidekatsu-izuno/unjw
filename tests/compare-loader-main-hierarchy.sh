#!/usr/bin/env bash
# A single deployment selects a different runtime-defined entry for each launch.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/Loader.java" <<'JAVA'
public class Loader extends ClassLoader {
    public Loader(ClassLoader parent) { super(parent); }
    @Override public Class<?> loadClass(String name) throws ClassNotFoundException {
        if (!name.equals("Entry")) return super.loadClass(name);
        Class<?> found = findLoadedClass(name);
        if (found != null) return found;
        String path = System.getProperty("scenario") + ".bin";
        try (var in = getParent().getResourceAsStream(path)) {
            byte[] bytes = in.readAllBytes();
            return defineClass(name, bytes, 0, bytes.length);
        } catch (java.io.IOException e) {
            throw new ClassNotFoundException(name, e);
        }
    }
}
JAVA
cat >"$work/Base.java" <<'JAVA'
public class Base {
    static { System.out.println("base init"); }
    protected static void main(String[] args) { System.out.println("inherited " + args[0]); }
}
JAVA
cat >"$work/DefaultEntry.java" <<'JAVA'
public interface DefaultEntry {
    default void main() { System.out.println("default " + getClass().getName()); }
}
JAVA
javac --release 25 -d "$work/app" "$work/Loader.java" "$work/Base.java" "$work/DefaultEntry.java"
modes=(privateArg badReturn inherited defaultMethod inheritedAbstractFailure inheritedCtorFailure invalid abstractClass staticFailure instanceFailure constructorFailure mainFailure threadFailure wrappedFailure)
if (( $# )); then modes=("$@"); fi
for mode in "${modes[@]}"; do
    declaration='public class Entry'
    case "$mode" in
        privateArg) methods='private static void main(String[] args) { throw new AssertionError(); } static void main() { System.out.println("fallback"); }' ;;
        badReturn) methods='public static int main(String[] args) { throw new AssertionError(); } void main() { System.out.println("instance fallback"); }' ;;
        inherited) declaration+=' extends Base'; methods='static void main() { throw new AssertionError(); }' ;;
        defaultMethod) declaration+=' implements DefaultEntry'; methods='Entry() { System.out.println("constructed"); }' ;;
        inheritedAbstractFailure) declaration='public abstract class Entry implements DefaultEntry'; methods='' ;;
        inheritedCtorFailure) declaration+=' implements DefaultEntry'; methods='private Entry() {}' ;;
        staticFailure|instanceFailure)
            methods='static { Thread.setDefaultUncaughtExceptionHandler((t,e) -> System.out.println("handler " + e)); if (System.getProperty("scenario") != null) throw new IllegalStateException("init"); }'
            if [[ $mode == staticFailure ]]; then methods+=' static'; fi
            methods+=' void main() { throw new AssertionError(); }' ;;
        constructorFailure) methods='Entry() { Thread.setDefaultUncaughtExceptionHandler((t,e) -> System.out.println("handler " + e)); throw new IllegalStateException("constructor"); } void main() { throw new AssertionError(); }' ;;
        mainFailure) methods='void main() { Thread.setDefaultUncaughtExceptionHandler((t,e) -> System.out.println("handler " + e)); throw new IllegalStateException("body"); }' ;;
        threadFailure) methods='static void main(String[] args) { String tag = args[0]; Thread.currentThread().setUncaughtExceptionHandler((t,e) -> System.out.println(tag + " " + t.getName() + " " + e)); throw new IllegalArgumentException("thread"); }' ;;
        wrappedFailure) methods='Entry() throws Exception { throw new java.lang.reflect.InvocationTargetException(new IllegalArgumentException("original")); } void main() { throw new AssertionError(); }' ;;
        invalid) methods='public static int main(String[] args) { return 1; }' ;;
        abstractClass) declaration='public abstract class Entry'; methods='void main() { throw new AssertionError(); }' ;;
        *) echo "Unknown scenario $mode" >&2; exit 2 ;;
    esac
    cat >"$work/Entry.java" <<JAVA
$declaration {
    static { System.out.println("entry init"); }
    $methods
}
JAVA
    javac --release 25 -cp "$work/app" -d "$work/alternate" "$work/Entry.java"
    cp "$work/alternate/Entry.class" "$work/app/$mode.bin"
done
jar cfe "$work/app.jar" Entry -C "$work/app" .
option=-Djava.system.class.loader=Loader
"$cli" wasm --java-version 25 "$option" "$work/app.jar" -o "$work/app.wasm"
mv "$work/app.jar" "$work/reference.jar"
failed=0
for mode in "${modes[@]}"; do
    expected=0 actual=0
    "$java" -Xshare:off "$option" "-Dscenario=$mode" -jar "$work/reference.jar" tail >"$work/ref" 2>"$work/ref.err" || expected=$?
    "$cli" run "-Dscenario=$mode" "$work/app.wasm" -- tail >"$work/out" 2>"$work/out.err" || actual=$?
    case "$mode" in
        mainFailure) [[ $expected == 1 ]]; grep -qx 'handler java.lang.IllegalStateException: body' "$work/ref" ;;
        threadFailure) [[ $expected == 1 ]]; grep -qx 'tail main java.lang.IllegalArgumentException: thread' "$work/ref" ;;
        wrappedFailure) [[ $expected == 1 ]]; grep -q 'java.lang.reflect.InvocationTargetException' "$work/ref.err" ;;
        invalid|abstractClass|*Failure) [[ $expected == 1 ]] ;;
        *) [[ $expected == 0 ]] ;;
    esac
    if diff -u "$work/ref" "$work/out" && diff -u "$work/ref.err" "$work/out.err" && [[ $actual == "$expected" ]]; then
        echo "PASS dynamic main $mode (Java 25)"
    else
        echo "FAIL dynamic main $mode (Java 25)" >&2
        head -c 1500 "$work/out.err" >&2
        failed=1
    fi
done
exit "$failed"
