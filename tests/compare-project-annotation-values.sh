#!/usr/bin/env bash
# Compare explicit and default annotation values in source and class files.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/{tools,lib}/1 empty src/main/java/app
cat >src/main/java/app/Sample.java <<'JAVA'
package app;
enum Mode { A,B }
@interface Child { String value(); int count() default 3; }
@interface Info {
    byte small() default -2;
    short medium() default 7;
    long wide() default 19L;
    float ratio() default 1.5f;
    double number() default -2.25;
    char letter() default 'A';
    boolean enabled() default true;
    String text() default "a\\nb";
    Mode mode() default Mode.B;
    Class<?> type() default String[].class;
    Class<?>[] types() default {int.class,void.class};
    Child child() default @Child("a,b=c%7C%25%3B");
    Child[] children() default {@Child("one"),@Child("two")};
    int[] values() default {1,2,3};
}
@Info(mode=Mode.A, values=5, small=4, child=@Child(value="x,y",count=1+2), text="hello")
public class Sample {}
@Info class Defaults {}
@java.lang.annotation.Repeatable(Tags.class)
@interface Tag { byte value(); String text() default ""; }
@interface Tags { Tag[] value(); }
@Tag(1) @Tag(value=-1,text="a=b,%7C") class Repeated {}
@interface Edge {
    String unicode() default "日本語";
    char escape() default '\n';
    float minus() default -0.0f;
    double whole() default 2.0;
    int[] empty() default {};
    int widened() default 'A';
    long wide() default 'B';
    float fraction() default 123L;
    double precise() default 1.1f;
    char narrowed() default 67;
    double positive() default 1.0/0.0;
    float negative() default -1.0f/0.0f;
    float nan() default 0.0f/0.0f;
}
@Edge class Special {}
JAVA
sed 's/package app;/package lib;/' src/main/java/app/Sample.java >Sample.java
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    Elements elements;
    void value(String key, AnnotationValue v) {
        Object o=v.getValue();
        System.out.println("VALUE "+key+" "+v);
        if (o instanceof List) {
            for (Object item : (List<?>)o) value(key+"[]",(AnnotationValue)item);
        } else if (o instanceof AnnotationMirror) {
            show((AnnotationMirror)o);
        } else if (o instanceof VariableElement) {
            System.out.println("ENUM "+((VariableElement)o).getEnclosingElement()+"."+o);
        } else if (o instanceof TypeMirror) {
            System.out.println("TYPE "+((TypeMirror)o).getKind()+" "+o);
        } else System.out.println("SCALAR "+o.getClass().getName()+" "+elements.getConstantExpression(o));
    }
    void show(AnnotationMirror annotation) {
        System.out.println("USE "+annotation);
        for (var pair : elements.getElementValuesWithDefaults(annotation).entrySet()) {
            String key=pair.getKey().getSimpleName().toString();
            value(key+" "+annotation.getElementValues().containsKey(pair.getKey()),pair.getValue());
        }
    }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        if (env.processingOver()) return true;
        elements=processingEnv.getElementUtils();
        for (String name : List.of("app.Sample","app.Defaults","lib.Sample","lib.Defaults","app.Repeated","lib.Repeated","app.Special","lib.Special")) {
            System.out.println("ELEMENT "+name);
            show(elements.getTypeElement(name).getAnnotationMirrors().get(0));
        }
        return true;
    }
}
JAVA
for id in tools lib; do
    base=repo/probe/$id/1/$id-1
    if [[ $id == tools ]]; then
        javac -proc:none --release 25 -d tools Check.java
    else
        javac -proc:none -Xlint:-options --release "$release" -d lib Sample.java
    fi
    jar cf "$base.jar" -C "$id" .
    echo "<project><groupId>probe</groupId><artifactId>$id</artifactId><version>1</version></project>" >"$base.pom"
done
javac -Xlint:-options --release "$release" -processorpath repo/probe/tools/1/tools-1.jar -processor probe.Check \
    -classpath repo/probe/lib/1/lib-1.jar -d reference src/main/java/app/Sample.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "dependencies":{"probe:lib":{"version":"1"}},
 "processors":["probe.Check"],"buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep -E '^(ELEMENT|USE|VALUE|SCALAR|TYPE|ENUM) ' actual >log
diff -u expected log
echo "PASS annotation values from source and classpath --release $release"
