#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}

# Include full batches and a short tail. Visit them out of order and then
# in reverse order to exercise both first-use and cached lookups.
cat > "$work/Literals.java" <<'JAVA'
public class Literals {
    static String get(int i) {
        switch (i) {
            case 0: return "";
            case 1: return "\u0000";
            case 2: return "\ud800";
            case 3: return "日本語🚀";
            case 4: return "pool";
JAVA
for i in {5..148}; do
    printf '            case %s: return "abcdefghij-1234567890-abcdefghij-%s";\n' "$i" "$i"
done >> "$work/Literals.java"
cat >> "$work/Literals.java" <<'JAVA'
            default: return null;
        }
    }
    static int choose(boolean first) {
        String value = first ? "abcdefghij-1234567890-abcdefghij-5"
                             : "abcdefghij-1234567890-abcdefghij-148";
        return value.hashCode();
    }
    static int appendLoop() {
        StringBuilder b = new StringBuilder(1);
        for (int i = 0; i < 40; i++) {
            b.append("abc").append("日本🚀").append("abc");
            if (i == 0) {
                String a = new String(new char[]{'a','b','c'});
                if (a.intern() == a) return -11;
            }
        }
        return b.length() * 31 + b.toString().hashCode();
    }
    public static int run() {
        String[] seen = new String[149];
        int total = choose(false) ^ appendLoop();
        String early = new String(new char[]{'p','o','o','l'}).intern();
        if (early != get(4)) return -1;
        for (int i = 0; i < seen.length; i++) {
            int j = i * 67 % seen.length;
            seen[j] = get(j);
        }
        for (int i = seen.length - 1; i >= 0; i--) {
            String s = get(i);
            if (s != seen[i] || s != new String(s).intern()) return -2;
            total = total * 31 + s.hashCode() + s.length();
        }
        return total ^ choose(true);
    }
    public static void main(String[] args) { System.out.println(run()); }
}
JAVA
javac --release 17 -encoding UTF-8 -d "$work" "$work/Literals.java"
jar cfe "$work/app.jar" Literals -C "$work" Literals.class
java -jar "$work/app.jar" > "$work/ref"
UNJW_TRACE_OPTIMIZATIONS=1 "$cli" compile --java-version 25 --entry 'Literals.run()I' "$work/app.jar" -o "$work/app.wasm" 2>"$work/trace" || { cat "$work/trace" >&2; exit 1; }
grep -q "unjw optimize loop-append-literal" "$work/trace"
"$cli" run --invoke Literals.run "$work/app.wasm" > "$work/out"
diff -u "$work/ref" "$work/out"
