#!/usr/bin/env bash
# Check Filer name validation, initial input ownership and module selection.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty src/main/java/p
echo 'package p; public class Main { public static class Nested {} } class Other {}' >src/main/java/p/Main.java
echo '@Deprecated package p;' >src/main/java/p/package-info.java
cat >Check.java <<'JAVA'
package probe;
import java.io.*;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.tools.*;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    void attempt(String kind,String name) {
        Filer f=processingEnv.getFiler();
        String result="created";
        try {
            if (kind.equals("source")) f.createSourceFile(name);
            else if (kind.equals("class")) f.createClassFile(name);
            else f.createResource(StandardLocation.CLASS_OUTPUT,name,"index.txt");
        } catch (IOException | IllegalArgumentException ex) {
            result=ex.getClass().getSimpleName()+" "+ex.getMessage();
        }
        System.out.println("NAME "+kind+" "+name+" "+result);
    }
    void resource(StandardLocation location, String pkg, String name, boolean write) {
        String result="accepted";
        try {
            Filer f=processingEnv.getFiler();
            if (write) f.createResource(location,pkg,name);
            else f.getResource(location,pkg,name);
        } catch (IOException | IllegalArgumentException ex) {
            result=ex.getClass().getSimpleName()+" "+ex.getMessage();
        }
        System.out.println("NAME "+location+" "+pkg+" ["+name+"] "+write+" "+result);
    }
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment env) {
        if (env.processingOver()) return true;
        for (String name:List.of("p.Main","p.Other","p.Main.Nested","p.package-info","package-info",
                "p..Broken","p.class","p.bad-name","p.package-info.","missing/p.New","java.base/p.New",
                "p.Valid","p.Valid")) attempt("source",name);
        for (String name:List.of("p.Valid","p.Main","p.package-info","package-info","q.package-info","module-info"))
            attempt("class",name);
        for (String name:List.of("x.y","bad-name","p.class","missing/p","java.base/p"))
            attempt("resource",name);
        for (String file:List.of("",".","..","/root","../escape","sub/../x","sub/./x","sub//x",
                "bad name","bad%xx","bad\\name","file:relative","%2Froot","sub/index.txt")) {
            resource(StandardLocation.CLASS_OUTPUT,"p",file,true);
            resource(StandardLocation.CLASS_PATH,"p",file,false);
        }
        resource(StandardLocation.CLASS_PATH,"missing/p","x",true);
        resource(StandardLocation.CLASS_PATH,"bad-name","x",true);
        resource(StandardLocation.PLATFORM_CLASS_PATH,"java.lang","String.class",false);
        resource(StandardLocation.PLATFORM_CLASS_PATH,"java.lang","Missing.class",false);
        resource(StandardLocation.MODULE_PATH,"bad-name","x",true);
        resource(StandardLocation.MODULE_PATH,"missing/bad-name","x",false);
        try {
            processingEnv.getFiler().createResource(StandardLocation.NATIVE_HEADER_OUTPUT,"p","probe.h");
            System.out.println("NAME header accepted");
        } catch (Exception e) {
            System.out.println("NAME header "+e.getClass().getSimpleName());
        }
        return true;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 25 -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac -Xlint:-options --release "$release" -processorpath "$base.jar" -processor probe.Check \
    -d reference src/main/java/p/*.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "processors":["probe.Check"],"buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep '^NAME ' actual >log
diff -u expected log
echo "PASS filer names and initial inputs --release $release"
