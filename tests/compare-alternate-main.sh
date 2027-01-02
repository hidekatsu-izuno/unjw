#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root="$work/root"
classes="$root"
options=(-Djava.system.class.loader=AlternateMainLoader)
manifest="$work/manifest"
if [[ -n ${1:-} ]]; then
    loader=$(realpath "$1")
    classes="$root/BOOT-INF/classes"
    mkdir -p "$classes"
    (cd "$root" && jar xf "$loader")
    options=()
    printf 'Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher\nStart-Class: Entry\nLoader-ClassLoader: AlternateMainLoader\n' >"$manifest"
else
    printf 'Main-Class: Entry\n' >"$manifest"
fi
cat >"$work/Entry.java" <<'JAVA'
public class Entry {
    static { System.out.println("unexpected linked initializer"); }
    public static void main(String[] args) { throw new AssertionError("linked main"); }
}
JAVA
javac --release "$version" -d "$classes" tests/fixtures/AlternateMainLoader.java "$work/Entry.java"
modes=(static)
if [[ $version -ge 25 && -z ${1:-} ]]; then modes+=(instance private); fi
if [[ -n ${1:-} ]]; then modes+=(noargs); fi
if [[ ${UNJW_TEST_UNLINKED:-0} == 1 ]]; then
    modes=(unlinked stub)
    if [[ -z ${1:-} ]]; then modes+=(missing); fi
fi
for mode in "${modes[@]}"; do
    case "$mode" in
        static|unlinked|stub|missing) method='public static void main(String[] args) { System.out.println(args.length); System.out.println(args[1]); }' ;;
        instance) method='Entry() { System.out.println("constructor"); } void main() { System.out.println("instance"); }' ;;
        private) method='private Entry() { throw new AssertionError(); } void main() { throw new AssertionError(); }' ;;
        noargs) method='public static void main() { System.out.println("no args"); }' ;;
    esac
    cat >"$work/Entry.java" <<JAVA
public class Entry {
    static {
        System.out.println("alternate initializer");
        System.out.println(Entry.class.getClassLoader() == Thread.currentThread().getContextClassLoader());
        System.out.println(Entry.class.getClassLoader() == ClassLoader.getSystemClassLoader());
    }
    $method
}
JAVA
    javac --release "$version" -d "$work/alternate" "$work/Entry.java"
    cp "$work/alternate/Entry.class" "$classes/alternate.bin"
    case "$mode" in
        unlinked) mv "$classes/Entry.class" "$work/linked.class" ;;
        stub)
            echo 'public class Entry { static { System.out.println("unexpected stub initialization"); } }' >"$work/Entry.java"
            javac --release "$version" -d "$classes" "$work/Entry.java" ;;
        missing)
            mv "$classes/Entry.class" "$work/stub.class"
            mv "$classes/alternate.bin" "$work/unused.bin" ;;
    esac
    jar c0fm "$work/app.jar" "$manifest" -C "$root" .
    expected=0
    "$java" -Xshare:off "${options[@]}" -jar "$work/app.jar" first "two words" >"$work/ref" 2>"$work/ref.err" || expected=$?
    if [[ $mode == missing ]]; then
        [[ $expected == 1 ]]
        grep -q "Could not find or load main class Entry" "$work/ref.err"
    elif [[ $mode == private ]]; then
        [[ $expected == 1 ]]
        grep -q "no non-private zero argument constructor" "$work/ref.err"
    else
        [[ $expected == 0 ]]
    fi
    "$cli" wasm --java-version "$version" "${options[@]}" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/$mode.jar"
    actual=0
    "$cli" run "$work/app.wasm" -- first "two words" >"$work/out" 2>"$work/out.err" || actual=$?
    diff -u "$work/ref.err" "$work/out.err"
    [[ $actual == "$expected" ]]
    diff -u "$work/ref" "$work/out"
    echo "PASS alternate main $mode (Java $version)"
done
