#!/usr/bin/env bash
# Compare RoundEnvironment searches and inherited repeatable annotations.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p src/main/java/app repo/probe/tools/1 empty
cat >Tag.java <<'JAVA'
package probe;
import java.lang.annotation.*;
@Inherited @Repeatable(Tags.class)
public @interface Tag { int value(); }
JAVA
cat >Tags.java <<'JAVA'
package probe;
import java.lang.annotation.*;
@Inherited public @interface Tags { Tag[] value(); }
JAVA
cat >Other.java <<'JAVA'
package probe;
import java.lang.annotation.*;
@Inherited public @interface Other {}
JAVA
# Older targets require an explicit TYPE_PARAMETER declaration context.
if (( release < 14 )); then
    sed -i '/^@Inherited/i @Target({ElementType.TYPE,ElementType.TYPE_PARAMETER,ElementType.FIELD,ElementType.METHOD,ElementType.PARAMETER})' Tag.java Tags.java Other.java
fi
cat >Base.java <<'JAVA'
package probe;
@Other @Tag(1) @Tag(2) public class Base {}
JAVA
cat >src/main/java/app/Main.java <<'JAVA'
package app;
import probe.*;
class Inherits extends Base {}
@Tag(3) class Single extends Inherits {}
class Next extends Single {}
@Tag(4) @Tag(5) class Many extends Next {}
@Other class Again extends Many {}
@Tag(6) interface Face {}
public class Main<@Other T> implements Face {
    @Tag(7) int field;
    @Other static class Member { @Tag(8) int nested; }
    @Tag(9) @Other <@Tag(10) U> void run(@Other int input) {}
}
JAVA
if ((release >= 17)); then
    echo 'record Pair(@Other @Tag(11) int x, @Other int y) {}' >>src/main/java/app/Main.java
fi
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.lang.model.util.*;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    void show(String name,Set<? extends Element> found) {
        StringBuilder text=new StringBuilder("FIND "+name);
        for (Element e:found) text.append(" ").append(e.getKind()).append("/").append(e.getSimpleName());
        System.out.println(text);
    }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        Elements el=processingEnv.getElementUtils();
        TypeElement tag=el.getTypeElement("probe.Tag"), tags=el.getTypeElement("probe.Tags"), other=el.getTypeElement("probe.Other");
        show("active",annotations);
        show("single",env.getElementsAnnotatedWith(tag));
        show("group",env.getElementsAnnotatedWith(Tags.class));
        show("other",env.getElementsAnnotatedWith(other));
        show("any",env.getElementsAnnotatedWithAny(tag,other,tags,tag));
        show("reverse",env.getElementsAnnotatedWithAny(tags,other,tag));
        Set<Class<? extends java.lang.annotation.Annotation>> names=new LinkedHashSet<>();
        names.add(Tag.class); names.add(Other.class); names.add(Tags.class);
        show("classes",env.getElementsAnnotatedWithAny(names));
        show("none",env.getElementsAnnotatedWithAny());
        TypeElement nonAnnotation=el.getTypeElement("java.lang.String");
        try {
            env.getElementsAnnotatedWith(nonAnnotation);
            throw new AssertionError("non-annotation accepted");
        } catch (IllegalArgumentException ex) {
            System.out.println("FIND invalid " + ex.getMessage());
        }
        try {
            env.getElementsAnnotatedWithAny(tag,nonAnnotation);
            throw new AssertionError("non-annotation accepted in union");
        } catch (IllegalArgumentException ex) {
            System.out.println("FIND invalid union " + ex.getMessage());
        }
        if (env.processingOver()) return true;
        for (Element e : env.getRootElements()) {
            StringBuilder text=new StringBuilder("ROOT ").append(e.getSimpleName());
            for (AnnotationMirror a:el.getAllAnnotationMirrors(e)) text.append(" ").append(a);
            Tag single=e.getAnnotation(Tag.class);
            text.append(" direct=").append(single==null ? 0 : single.value());
            for (Tag value:e.getAnnotationsByType(Tag.class)) text.append(" ").append(value.value());
            System.out.println(text);
        }
        return true;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none -Xlint:-options --release "$release" -d tools Tag.java Tags.java Other.java Base.java
javac -proc:none --release 25 -classpath tools -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac -Xlint:-options --release "$release" -cp "$base.jar" -processor probe.Check -d reference src/main/java/app/Main.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "processors":["probe.Check"],"buildDependencies":{"probe:tools":{"version":"1","scope":"provided"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep -E '^(FIND|ROOT) ' actual >log
diff -u expected log
echo "PASS round searches and inherited repeatable annotations --release $release"
