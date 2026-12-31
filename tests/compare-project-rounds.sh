#!/usr/bin/env bash
# Use javac as a reference. The unjw invocation has no external toolchain.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p src/main/java/app tools repo/sample/tools/1 empty reference
cat >Mark.java <<'JAVA'
package sample;
import java.lang.annotation.*;
@Retention(RetentionPolicy.SOURCE)
public @interface Mark { String value(); }
JAVA
cat >Extra.java <<'JAVA'
package sample;
public @interface Extra {}
JAVA
cat >Inspect.java <<'JAVA'
package sample;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.SourceVersion;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;

@SupportedAnnotationTypes("sample.Mark")
@SupportedSourceVersion(SourceVersion.RELEASE_17)
public class Inspect extends AbstractProcessor {
    public Inspect() { System.out.println("ROUND construct Inspect"); }
    private int round;
    private RoundEnvironment firstRound;
    private Set<? extends Element> firstRoots;
    private TypeElement firstMark;
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment env) {
        Elements elements = processingEnv.getElementUtils();
        Types types = processingEnv.getTypeUtils();
        round++;
        System.out.println("ROUND environment " + env);
        if (firstRound == null) {
            firstRound = env;
            firstRoots = env.getRootElements();
            firstMark = elements.getTypeElement("sample.Mark");
        } else {
            System.out.println("ROUND retained " + (firstRound == env)
                + " " + firstRound.processingOver() + " " + firstRound.errorRaised()
                + " " + firstRoots + " " + firstRound.getRootElements()
                + " " + firstRound.getElementsAnnotatedWith(firstMark).size()
                + " " + firstRound.getElementsAnnotatedWith(Mark.class).size()
                + " " + firstRound.getElementsAnnotatedWithAny(firstMark).size());
        }
        System.out.println("ROUND " + round + " " + env.processingOver() + " " + annotations.size()
            + " " + env.getRootElements().size());
        if (env.processingOver()) return true;
        TypeElement mark = elements.getTypeElement("sample.Mark");
        if (!annotations.contains(mark)) throw new AssertionError();
        Set<? extends Element> marked = env.getElementsAnnotatedWith(Mark.class);
        if (!marked.equals(env.getElementsAnnotatedWith(mark))) throw new AssertionError();
        for (Element e : marked) {
            if (!e.getAnnotation(Mark.class).value().equals(e.getAnnotationMirrors().get(0)
                    .getElementValues().values().iterator().next().getValue())) throw new AssertionError();
            Mark first=e.getAnnotation(Mark.class);
            Mark second=e.getAnnotation(Mark.class);
            if (!first.equals(second) || first.equals(null)
                || first.hashCode()!=((127*"value".hashCode()) ^ first.value().hashCode()))
                throw new AssertionError("annotation equality");
            AnnotationMirror annotation = e.getAnnotationMirrors().get(0);
            if (!types.isSameType(annotation.getAnnotationType(), mark.asType())) throw new AssertionError();
            System.out.println("ITEM " + e.getKind() + " " + e.getSimpleName() + " " + elements.getPackageOf(e)
                + " " + annotation.getElementValues().values().iterator().next().getValue());
            if (e.getKind() == ElementKind.FIELD) {
                TypeElement list = elements.getTypeElement("java.util.List");
                if (!types.isSameType(e.asType(),types.getDeclaredType(list,elements.getTypeElement("java.lang.String").asType())))
                    throw new AssertionError();
                System.out.println("FIELD " + e.asType() + " " + types.erasure(e.asType()));
            }
        }
        TypeElement app = elements.getTypeElement("app.Main");
        if (types.asElement(app.asType()) != app) throw new AssertionError();
        TypeElement base = elements.getTypeElement("app.Base");
        if (!types.isSubtype(app.asType(), base.asType())) throw new AssertionError();
        if (!types.isAssignable(app.asType(), base.asType())) throw new AssertionError();
        if (!types.isSameType(app.getSuperclass(),base.asType())) throw new AssertionError();
        System.out.println("TYPE " + elements.getBinaryName(app) + " " + app.getSuperclass()
            + " " + types.boxedClass(types.getPrimitiveType(TypeKind.INT)));
        if (round==1) {
            try (var out = processingEnv.getFiler().createSourceFile("app.Generated").openWriter()) {
                out.write("package app; @sample.Mark(\"next\") @sample.Extra class Generated { }");
            } catch (java.io.IOException ex) { throw new RuntimeException(ex); }
        }
        return true;
    }
}
JAVA
cat >Later.java <<'JAVA'
package sample;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.SourceVersion;
import javax.lang.model.element.*;
@SupportedAnnotationTypes("sample.*")
@SupportedSourceVersion(SourceVersion.RELEASE_17)
public class Later extends AbstractProcessor {
    public Later() { System.out.println("ROUND construct Later"); }
    public boolean process(Set<? extends TypeElement> a, RoundEnvironment r) {
        if (!r.processingOver()) {
            if (a.size()!=1 || !a.iterator().next().getQualifiedName().contentEquals("sample.Extra"))
                throw new AssertionError("already claimed");
            System.out.println("WILDCARD " + a.iterator().next());
        }
        return true;
    }
}
JAVA
cat >src/main/java/app/Main.java <<'JAVA'
package app;
import sample.Mark;
import java.util.List;
class Base {}
@Mark("first")
public class Main extends Base {
    @Mark("list") private List<String> items;
    @Mark("call") void call(@Mark("param") int count) {}
    @Mark("nested") static class Nested {}
    Generated generated;
}
JAVA
javac --release 17 -proc:none -d tools Mark.java Extra.java Inspect.java Later.java
base=repo/sample/tools/1/tools-1
jar cf "$base.jar" -C tools .
echo '<project><groupId>sample</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac --release "$release" -cp "$base.jar" -processor sample.Inspect,sample.Later -d reference src/main/java/app/Main.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "processors":["sample.Inspect","sample.Later"],
  "buildDependencies":{"sample:tools":{"version":"1","scope":"provided"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual
grep -E '^(ROUND|ITEM|TYPE|FIELD|WILDCARD) ' actual >log
diff -u expected log
jar tf build/app.jar | grep -qx 'app/Generated.class'
echo "PASS annotation selection, claiming, generated rounds, elements and types --release $release"
