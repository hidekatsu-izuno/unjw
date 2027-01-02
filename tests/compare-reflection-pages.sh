#!/usr/bin/env bash
# Exercise dense and sparse parameter positions across several metadata pages.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
# The same erased signature occurs with explicit, implicit and malformed names.
cat > "$work/Named.java" <<'JAVA'
public class Named {
    public void named(final String label, int count) {}
    public void malformed(String wrong, int count) {}
}
JAVA
javac --release 17 -parameters -d "$work/classes" "$work/Named.java"
python3 - "$work/classes/Named.class" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
data = path.read_bytes()
assert data.count(b"wrong") == 1
# '/' is illegal in the unqualified name of a parameter.
path.write_bytes(data.replace(b"wrong", b"wr/ng"))
PYTHON
{
    cat <<'JAVA'
import java.lang.annotation.*;
import java.lang.reflect.*;
import java.util.List;
public class MetadataPages {
    @Retention(RetentionPolicy.RUNTIME) @interface Mark {}
    public static class Target {
        public Target(String id, int count) {}

JAVA
    count=750
    if [[ ${1:-} == --runs ]]; then count=180; fi
    for ((i=0; i<count; ++i)); do
        # Several consecutive IDs, a different type, a gap and an isolated
        # ID exercise both the taken and missed sparse range branches.
        if [[ ${1:-} == --runs ]]; then
            case $((i % 20)) in
                0|1|2|3|6) variant=3 ;;
                4|7|8) variant=6 ;;
                9) variant=8 ;;
                *) variant=1 ;;
            esac
            # Preserve the same Java checks based on the suffix modulo 9.
            printf -v name 'r%04d' "$((9 * i + variant))"
        else
            name=m$i
            variant=$((i % 9))
        fi
        case $variant in
            0) args='' ;;
            1) args='int n' ;;
            2) args='String a, int b, long c' ;;
            3) args='String a, int b, long c, List<String> names' ;;
            6) args='String a, int b, long c, List<Integer> values' ;;
            4|7) args='String a, int... numbers' ;;
            8) args='String a, int b, long c, List<Double> special' ;;
            *) args='String a, int b' ;;
        esac
        printf 'public void %s(%s) {}\n' "$name" "$args"
    done
    cat <<'JAVA'
        public void marked(@Mark String a, int b) {}
    }
    static Parameter[] check(Executable executable) {
        Parameter[] params = executable.getParameters();
        Parameter[] again = executable.getParameters();
        Class<?>[] types = executable.getParameterTypes();
        Type[] generic = executable.getGenericParameterTypes();
        if (generic.length != types.length) throw new AssertionError(executable);
        if (params == again || params.length != types.length) throw new AssertionError(executable);
        if (types.length > 0) {
            if ((generic.getClass() == Class[].class) != (types.length < 4))
                throw new AssertionError(executable);
            Type[] other = executable.getGenericParameterTypes();
            other[0] = null;
            if (generic[0] != types[0] || executable.getGenericParameterTypes()[0] != types[0])
                throw new AssertionError(executable);
            Class<?>[] copy = executable.getParameterTypes();
            copy[0] = null;
            if (types[0] == null || executable.getParameterTypes()[0] != types[0]) {
                throw new AssertionError(executable);
            }
        }
        for (int i = 0; i < params.length; i++) {
            Parameter p = params[i];
            if (p != again[i] || p.getDeclaringExecutable() != executable
                    || p.getType() != types[i] || p.hashCode() != (executable.hashCode() ^ i)
                    || p.isNamePresent() || !p.getName().equals("arg" + i)
                    || p.isVarArgs() != (executable.isVarArgs() && i == params.length - 1)) {
                throw new AssertionError(executable);
            }
        }
        return params;
    }
    public static void main(String[] args) throws Exception {
        check(Target.class.getConstructor(String.class, int.class));
        Method named = Named.class.getMethod("named", String.class, int.class);
        Parameter[] explicit = named.getParameters();
        if (!explicit[0].isNamePresent() || !explicit[0].getName().equals("label")
                || !Modifier.isFinal(explicit[0].getModifiers())
                || !explicit[1].getName().equals("count") || explicit[1].getModifiers() != 0)
            throw new AssertionError(named);
        Method malformed = Named.class.getMethod("malformed", String.class, int.class);
        for (int attempt = 0; attempt < 2; attempt++) {
            try {
                malformed.getParameters();
                throw new AssertionError(malformed);
            } catch (MalformedParametersException expected) {
                System.out.println("malformed");
            }
        }
        int count = 0, positions = 0, marked = 0;
        for (Method m : Target.class.getDeclaredMethods()) {
            count++;
            Annotation[][] first = m.getParameterAnnotations();
            Annotation[][] second = m.getParameterAnnotations();
            if (first == second || first.length != m.getParameterCount()) throw new AssertionError();
            Parameter[] params = check(m);
            for (int i = 0; i < first.length; ++i) {
                positions++;
                Type actual = params[i].getParameterizedType();
                if (i == 3) {
                    int suffix = Integer.parseInt(m.getName().substring(1));
                    Class<?> expected = suffix % 9 == 3 ? String.class : suffix % 9 == 6 ? Integer.class : Double.class;
                    if (!(actual instanceof ParameterizedType type)
                            || type.getRawType() != List.class
                            || type.getActualTypeArguments()[0] != expected) throw new AssertionError(m);
                } else if (actual != params[i].getType()) throw new AssertionError(m);
                if (first[i].length != second[i].length) throw new AssertionError();
                if (m.getName().equals("marked")) {
                    marked += first[i].length;
                } else if (first[i] == second[i] || first[i].length != 0) {
                    throw new AssertionError();
                }
            }
        }
        System.out.println(count + "/" + positions + "/" + marked);
    }
}
JAVA
} > "$work/MetadataPages.java"
javac --release 17 -cp "$work/classes" -d "$work/classes" "$work/MetadataPages.java"
jar cfe "$work/app.jar" MetadataPages -C "$work/classes" .
java -jar "$work/app.jar" > "$work/expected"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
if [[ ${UNJW_REPORT_SIZE:-0} == 1 ]]; then echo "MetadataPages Wasm $(wc -c <"$work/app.wasm") bytes"; fi
"$cli" run "$work/app.wasm" > "$work/actual"
diff -u "$work/expected" "$work/actual"
echo 'PASS reflection metadata pages'
