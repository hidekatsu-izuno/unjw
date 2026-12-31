#!/usr/bin/env bash
# Verify unjw test compiles src/main/java and src/test/java into two JARs,
# links a single test Wasm with AOT caching, and invokes the test launcher's main.
set -euo pipefail
cd "$(dirname "$0")/.."
cli="$PWD/target/debug/unjw"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/proj/src/main/java/example" "$work/proj/src/main/resources" \
         "$work/proj/src/test/java/example" "$work/proj/src/test/resources" \
         "$work/cache" "$work/launcher-src/org/junit/platform/console" "$work/launcher-cls" \
         "$work/dep-src/dep" "$work/dep-cls" \
         "$work/proj/repo/org/junit/platform/junit-platform-console/1" \
         "$work/proj/repo/example/helper/1"
export XDG_CACHE_HOME="$work/cache"

# Build a lightweight mock org.junit.platform.console.ConsoleLauncher in the local Maven repo.
cat >"$work/launcher-src/org/junit/platform/console/ConsoleLauncher.java" <<'JAVA'
package org.junit.platform.console;

import java.lang.reflect.Method;
import java.util.Arrays;

public class ConsoleLauncher {
    public static void main(String[] args) throws Exception {
        System.out.println("launcher=" + ConsoleLauncher.class.getName());
        System.out.println("args=" + String.join(" ", args));
        System.out.println("stage=" + System.getProperty("stage"));
        String cp = System.getProperty("java.class.path");
        System.out.println("cp_is_test_jar=" + (cp != null && cp.endsWith("demo-test.jar")));
        Class<?> testClass = Class.forName("example.CalcTest");
        Method run = testClass.getDeclaredMethod("run", String[].class);
        run.setAccessible(true);
        boolean ok = (Boolean) run.invoke(null, (Object) args);
        if (!ok) {
            System.exit(1);
        }
    }
}
JAVA
javac --release 17 -d "$work/launcher-cls" "$work/launcher-src/org/junit/platform/console/ConsoleLauncher.java"
jar cf "$work/proj/repo/org/junit/platform/junit-platform-console/1/junit-platform-console-1.jar" -C "$work/launcher-cls" .
cat >"$work/proj/repo/org/junit/platform/junit-platform-console/1/junit-platform-console-1.pom" <<'XML'
<project><groupId>org.junit.platform</groupId><artifactId>junit-platform-console</artifactId><version>1</version></project>
XML

# Build a main compile dependency to ensure --split-jar in wasm config is ignored for tests.
cat >"$work/dep-src/dep/Extra.java" <<'JAVA'
package dep;
public class Extra {
    public static int offset() { return 10; }
}
JAVA
javac --release 17 -d "$work/dep-cls" "$work/dep-src/dep/Extra.java"
jar cf "$work/proj/repo/example/helper/1/helper-1.jar" -C "$work/dep-cls" .
cat >"$work/proj/repo/example/helper/1/helper-1.pom" <<'XML'
<project><groupId>example</groupId><artifactId>helper</artifactId><version>1</version></project>
XML

cd "$work/proj"
cat >src/main/java/example/Calc.java <<'JAVA'
package example;
import dep.Extra;
public class Calc {
    static int add(int a, int b) {
        return a + b + Extra.offset();
    }
}
JAVA
printf 'main-res\n' >src/main/resources/config.txt

cat >src/test/java/example/CalcTest.java <<'JAVA'
package example;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;

class CalcTest {
    static boolean run(String[] args) throws Exception {
        boolean assertionsEnabled = false;
        assert (assertionsEnabled = true);
        if (!assertionsEnabled) {
            throw new IllegalStateException("assertions must be enabled");
        }
        int sum = Calc.add(2, 3);
        String res;
        try (InputStream in = CalcTest.class.getResourceAsStream("/config.txt")) {
            res = new String(in.readAllBytes(), StandardCharsets.UTF_8).trim();
        }
        System.out.println("sum=" + sum + " res=" + res);
        for (String a : args) {
            if ("--fail".equals(a)) {
                return false;
            }
        }
        return sum == 15 && "test-res".equals(res);
    }
}
JAVA
cat >src/test/java/example/CustomRunner.java <<'JAVA'
package example;
public class CustomRunner {
    public static void main(String[] args) throws Exception {
        System.out.println("custom=" + String.join(",", args) + ":" + System.getProperty("stage"));
        if (!CalcTest.run(args)) {
            System.exit(2);
        }
    }
}
JAVA
printf 'test-res\n' >src/test/resources/config.txt

# Library project (no project.mainClass), with --split-jar in wasm config.
cat >unjw.config.json <<'JSON'
{
  "project": {"name": "demo"},
  "dependencies": {"example:helper": "1"},
  "devDependencies": {"org.junit.platform:junit-platform-console": "1"},
  "compile": {"args": ["--release", "17"]},
  "wasm": {"args": ["--split-jar", "helper-1.jar"]},
  "test": {"args": ["-Dstage=test", "--allow-env", "--launcher=NOT_A_LAUNCHER"]},
  "build": {"repositories": ["repo"]}
}
JSON

"$cli" test --help >/dev/null
test ! -f unjw.lock

# 1. Default launcher (ConsoleLauncher) with default args ("execute --scan-classpath").
"$cli" test -- --offline >actual 2>err1
test -s build/demo.jar
test -s build/demo-test.jar
test -s build/demo-test.wasm
test ! -e build/demo-test.libs
test -s unjw.lock
test "$(echo *.lock)" = unjw.lock
grep -q '"tests":' unjw.lock
if jar tf build/demo.jar | grep -q 'CalcTest'; then exit 1; fi
jar tf build/demo-test.jar | grep -q '^example/CalcTest.class$'

java -Dstage=test -ea -jar build/demo-test.jar execute --scan-classpath >expected
diff -u expected actual
if [[ $(uname -s) == Linux ]]; then
    grep -q 'AOT created' err1
fi

# 2. Second run with explicit args reuses compiled classes, test Wasm, and AOT cache.
"$cli" test --offline --locked -Dstage=override -- --select-class=example.CalcTest >actual2 2>err2
grep -q 'Reusing compiled classes' err2
grep -q 'Reusing test Wasm' err2
if [[ $(uname -s) == Linux ]]; then
    grep -q 'AOT reused' err2
fi
grep -Fxq 'args=--select-class=example.CalcTest' actual2
grep -Fxq 'stage=override' actual2

# 3. Failing test propagates non-zero exit code.
set +e
"$cli" test --offline --locked -- --fail >fail.out 2>fail.err
status=$?
set -e
test "$status" -eq 1

# 4. Custom launcher via --launcher CLI option.
"$cli" test -- --offline --locked --launcher example.CustomRunner -- arg1 arg2 >custom.out 2>custom.err
grep -Fxq 'custom=arg1,arg2:test' custom.out
grep -Fxq 'sum=15 res=test-res' custom.out

# 5. Missing launcher produces a clear error.
if "$cli" test --offline --locked --launcher example.DoesNotExist >out 2>missing.err; then exit 1; fi
grep -q 'missing test launcher class example.DoesNotExist' missing.err

# 6. Default ConsoleLauncher missing from devDependencies reports guidance.
cat >unjw.config.json <<'JSON'
{
  "project": {"name": "demo"},
  "dependencies": {"example:helper": "1"},
  "compile": {"args": ["--release", "17"]},
  "build": {"repositories": ["repo"]}
}
JSON
if "$cli" test --offline >out 2>nojunit.err; then exit 1; fi
grep -q 'org.junit.platform.console.ConsoleLauncher' nojunit.err

echo 'PASS two-JAR test build, single test Wasm, AOT cache, default and custom launchers'
