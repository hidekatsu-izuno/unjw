#!/usr/bin/env bash
# Compare a deliberately failed build, including the final callback.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty src/main/java/app
echo 'package app; public class Main {}' >src/main/java/app/Main.java
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import java.io.*;
import javax.annotation.processing.*;
import javax.lang.model.SourceVersion;
import javax.lang.model.element.*;
import javax.tools.*;
public class Check extends AbstractProcessor {
    int versions, types, options;
    public SourceVersion getSupportedSourceVersion() { versions++; return SourceVersion.RELEASE_17; }
    public Set<String> getSupportedOptions() { options++; return Set.of("flag","key"); }
    public Set<String> getSupportedAnnotationTypes() { types++; return Set.of("*"); }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        System.out.println("ERR round "+env.processingOver()+" "+env.errorRaised()+" "+
            env.getRootElements().size()+" "+versions+" "+types+" "+options);
        if (env.processingOver()) return false;
        Map<String,String> opts=processingEnv.getOptions();
        System.out.println("ERR options identity "+(opts==processingEnv.getOptions())+" "+opts.keySet());
        Locale initial=Locale.getDefault();
        try {
            Locale.setDefault(initial.equals(Locale.JAPAN) ? Locale.FRANCE : Locale.JAPAN);
            System.out.println("ERR locale "+initial.equals(processingEnv.getLocale()));
        } finally { Locale.setDefault(initial); }
        System.out.println("ERR opts "+opts.containsKey("flag")+" "+opts.get("flag")+" "+opts.get("key"));
        try { opts.put("key","changed"); }
        catch (UnsupportedOperationException e) { System.out.println("ERR immutable"); }
        Filer f=processingEnv.getFiler();
        try {
            JavaFileObject file=f.createSourceFile("app.Generated");
            try (Writer out=file.openWriter()) { out.write("package app; class Generated {}"); }
            try { file.openWriter(); } catch (IOException e) { System.out.println("ERR reopened"); }
            try { f.createClassFile("app.Generated"); } catch (FilerException e) { System.out.println("ERR duplicate"); }
            try { f.getResource(StandardLocation.SOURCE_OUTPUT,"app","Generated.java"); }
            catch (FilerException e) { System.out.println("ERR conflict"); }
        } catch (IOException e) { throw new RuntimeException(e); }
        processingEnv.getMessager().printMessage(Diagnostic.Kind.ERROR,"expected failure");
        processingEnv.getMessager().printError("error at type",processingEnv.getElementUtils().getTypeElement("app.Main"));
        processingEnv.getMessager().printError("error without element");
        System.out.println("ERR immediate "+env.errorRaised());
        return false;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 25 -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
if javac --release "$release" -Aflag -Akey=a=b -processorpath "$base.jar" -processor probe.Check -d reference src/main/java/app/Main.java >expected 2>diagnostics; then exit 1; fi
grep -q 'expected failure' diagnostics
grep -q 'error at type' diagnostics
grep -q 'error without element' diagnostics
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release","-Aflag","-Akey=a=b"]},
 "processors":["probe.Check"],
  "buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
if PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual 2>&1; then exit 1; fi
grep -q 'expected failure' actual || { cat actual; exit 1; }
grep -q 'error at type' actual || { cat actual; exit 1; }
grep -q 'error without element' actual || { cat actual; exit 1; }
grep '^ERR ' actual >log
diff -u expected log
test ! -e build/app.jar
echo "PASS processor options, Filer collisions and failed final round --release $release"
