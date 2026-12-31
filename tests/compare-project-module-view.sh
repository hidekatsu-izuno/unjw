#!/usr/bin/env bash
# A modern processor can query modules while compiling a pre-module project.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-8}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty src/main/java/app
echo 'package app; @interface Marker {} @Marker public class Main { public static class Nested {} }' >src/main/java/app/Main.java
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.lang.model.util.*;
@interface OnlyOnProcessorPath {}
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    String module(Element e) {
        if (e==null) return "null";
        ModuleElement m=(ModuleElement)e;
        return m.isUnnamed() ? "<unnamed>" : m.getQualifiedName().toString();
    }
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment env) {
        if (env.processingOver()) return true;
        Elements el=processingEnv.getElementUtils();
        System.out.println("VIEW processor-only " + env.getElementsAnnotatedWith(OnlyOnProcessorPath.class).size());
        try {
            System.out.println("VIEW processor-only union " +
                env.getElementsAnnotatedWithAny(Set.of(OnlyOnProcessorPath.class)).size());
        } catch (NullPointerException ex) {
            System.out.println("VIEW processor-only union NullPointerException");
        }
        Set<String> names=new TreeSet<>();
        for (ModuleElement m:el.getAllModuleElements()) names.add(module(m));
        System.out.println("VIEW modules "+names);
        for (String n:List.of("","java.base","java.compiler","missing")) {
            ModuleElement m=el.getModuleElement(n);
            System.out.println("VIEW module "+n+"="+module(m));
        }
        for (String n:List.of("app.Main","app.Main.Nested","java.lang.String","java.util.Map.Entry","javax.tools.ToolProvider")) {
            TypeElement t=el.getTypeElement(n);
            PackageElement p=el.getPackageOf(t);
            System.out.println("VIEW type "+n+" "+module(el.getModuleOf(t))+" "+el.getAllTypeElements(n).size());
            System.out.println("VIEW package "+p+" "+module(el.getModuleOf(p))+" "+module(p.getEnclosingElement())
                +" "+el.getAllPackageElements(p.getQualifiedName()).size());
        }
        for (String n:List.of("","app","java","java.lang","javax","javax.tools","missing")) {
            PackageElement p=el.getPackageElement(n);
            System.out.println("VIEW lookup "+n+" "+(p!=null)+" "+el.getAllPackageElements(n).size());
        }
        return true;
    }
}
JAVA
cat >Malformed.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Malformed extends AbstractProcessor {
    public Set<String> getSupportedAnnotationTypes() { return Set.of("/app.Marker"); }
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment env) {
        System.out.println("VIEW invalid module matched");
        return false;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 25 -d tools Check.java Malformed.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac -Xlint:-options --release "$release" -processorpath "$base.jar" -processor probe.Malformed,probe.Check \
    -d reference src/main/java/app/Main.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "processors":["probe.Malformed","probe.Check"],"buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep '^VIEW ' actual >log
diff -u expected log
echo "PASS module and package visibility --release $release"
