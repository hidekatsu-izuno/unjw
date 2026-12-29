#!/usr/bin/env bash
# Run via tools/low-load bash benchmarks/measure-java-compiler.sh
set -euo pipefail
cd "$(dirname "$0")/.."
cli="$PWD/target/debug/unjw"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir src classes out
cat > Measure.java <<'JAVA'
import javax.tools.JavaCompiler;
import javax.tools.ToolProvider;

public class Measure {
    public static void main(String[] args) {
        JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
        for (String name : args) {
            for (int i = 0; i < 11; i++) {
                long start = System.nanoTime();
                int status = compiler.run(null, null, null, "-proc:none", "-d", "out",
                        "-classpath", "classes", "-sourcepath", "src", "src/" + name + ".java");
                long elapsed = System.nanoTime() - start;
                if (status != 0) throw new AssertionError(status);
                System.out.println(name + " " + elapsed);
            }
        }
    }
}
JAVA
javac --release 25 -d classes Measure.java
jar cfe measure.jar Measure -C classes .
python3 - <<'PY'
from pathlib import Path

for name in ['Small', 'Large', 'Chain', 'Comments', 'Unicode']:
    body = 'public class ' + name + ' {\n'
    if name == 'Chain':
        body += 'Dep0 field;\n'
    if name == 'Comments':
        body += '// long comment containing Java source\n' * 25000
    if name == 'Unicode':
        body += '// 日本語のコメントと改行\r\n' * 10000
    for n in range(500 if name in ('Large', 'Chain') else 1):
        body += f'    public static int method{n}(int x) {{ return x + {n}; }}\n'
    Path(f'src/{name}.java').write_text(body + '}\n', encoding='utf-8')
for i in range(10):
    field = f'Dep{i+1} field;' if i < 9 else ''
    Path(f'src/Dep{i}.java').write_text(f'public class Dep{i} {{ {field} }}')
PY
# Keep previously emitted classes off the class path across repeats.
"$cli" run --java-version 25 --allow-dir "$work::." measure.jar -- \
    Small Large Chain Comments Unicode > times
python3 - <<'PY'
from pathlib import Path
from statistics import median

times = {}
for line in Path('times').read_text().splitlines():
    name, ns = line.split()
    times.setdefault(name, []).append(int(ns) / 1e6)
for name in ['Small', 'Large', 'Chain', 'Comments', 'Unicode']:
    samples = times[name][2:]
    assert len(samples) == 9
    print(f'{name:10} median {median(samples):8.3f} ms  range {min(samples):.3f}–{max(samples):.3f} ms')
PY
sha256sum out/{Small,Large,Chain,Dep{0..9},Comments,Unicode}.class
