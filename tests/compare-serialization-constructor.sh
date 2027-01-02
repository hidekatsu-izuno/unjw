#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XX:-UsePerfData -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
# The Java 8 symbol archive omits the internal packages used here.
flags=(--release 11)
if ((release == 8)); then flags=(-source 8 -target 8); fi
probe=SerializationConstructorProbe
sources=(tests/fixtures/SerializationConstructorProbe.java)
if [[ ${1:-} == --rows ]]; then
    probe=SerializationRowsProbe
    # Cross the 8-bit table boundary and revisit early rows after late ones.
    {
        cat <<'JAVA'
import java.lang.reflect.Constructor;
import sun.reflect.ReflectionFactory;

public class SerializationRowsProbe {
    static class Base {
        final int value;
        protected Base() { value = -1; }
        protected Base(int value) { this.value = value; }
    }
    static class Middle extends Base implements java.io.Serializable {
        int skipped = 17;
    }
JAVA
        for ((i=0; i<260; i++)); do
            echo "    static class Leaf$i extends Middle {}"
        done
        echo '    static final Class<?>[] types = {'
        for ((i=0; i<260; i++)); do echo "        Leaf$i.class,"; done
        cat <<'JAVA'
    };
    public static void main(String[] args) throws Exception {
        ReflectionFactory f = ReflectionFactory.getReflectionFactory();
        Constructor<?> base = Base.class.getDeclaredConstructor(int.class);
        for (int i = types.length - 1; i >= 0; i--) {
            Class<?> type = types[i];
            Middle first = (Middle) f.newConstructorForSerialization(type).newInstance();
            Middle second = (Middle) f.newConstructorForSerialization(type, base).newInstance(i);
            if (first.getClass() != type || second.getClass() != type ||
                    first.value != -1 || second.value != i || first.skipped != 0 ||
                    second.skipped != 0 || type.getDeclaredConstructors().length != 1)
                throw new AssertionError(i);
        }
        System.out.println(types.length);
    }
}
JAVA
    } >"$work/$probe.java"
    sources=("$work/$probe.java")
fi
javac "${flags[@]}" -Xlint:-options -d "$work/classes" "${sources[@]}" \
    2>"$work/javac.log" || { cat "$work/javac.log" >&2; exit 1; }
jar cfe "$work/probe.jar" "$probe" -C "$work/classes" .
"$java" -XX:-UsePerfData -jar "$work/probe.jar" >"$work/expected"
"$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
mv "$work/probe.jar" "$work/original.jar"
"$cli" run "$work/probe.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS $probe (Java $release)"
