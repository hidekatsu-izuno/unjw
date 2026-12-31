#!/usr/bin/env bash
# A .java resource is not a compilation unit. Closing a source file is what
# publishes it to the next round, final compilation and source attachment.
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
import java.io.*;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.tools.*;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    int round;
    void checkAccess(Filer f, FileObject output) throws IOException {
        for (int op=0;op<9;op++) {
            try {
                switch (op) {
                    case 0: output.openReader(false); break;
                    case 1: output.getCharContent(true); break;
                    case 2: output.openInputStream(); break;
                    case 3: output.openOutputStream(); break;
                    case 4: output.openWriter(); break;
                    case 5: f.createSourceFile("app.Template"); break;
                    case 6: f.createResource(StandardLocation.SOURCE_OUTPUT,"app","Template.java"); break;
                    case 7: f.getResource(StandardLocation.SOURCE_OUTPUT,"app","Template.java"); break;
                    default: f.createResource(StandardLocation.CLASS_PATH,"app","ignored.txt");
                }
                throw new AssertionError("accepted invalid operation "+op);
            } catch (IOException | IllegalStateException | IllegalArgumentException ex) {
                String message=ex.getMessage();
                if (message!=null) message=message.replace(output.getName(),"<output>");
                System.out.println("SOURCE access "+op+" "+ex.getClass().getSimpleName()+" "+message);
            }
        }
        System.out.println("SOURCE delete "+output.delete());
        FileObject missing=f.getResource(StandardLocation.CLASS_OUTPUT,"app","absent.txt");
        System.out.println("SOURCE input-java "+(missing instanceof JavaFileObject));
        try {
            missing.openInputStream();
            throw new AssertionError("opened absent output");
        } catch (IOException ex) {
            System.out.println("SOURCE missing "+ex.getClass().getSimpleName());
        }
    }
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment env) {
        Filer f=processingEnv.getFiler();
        System.out.println("SOURCE "+(++round)+" "+env.processingOver()+" "+env.getRootElements());
        try {
            if (round==1) {
                FileObject template=f.createResource(StandardLocation.SOURCE_OUTPUT,"app","Template.java");
                JavaFileObject source=(JavaFileObject)template;
                System.out.println("SOURCE resource "+source.getKind()+" "+
                    source.isNameCompatible("Template", JavaFileObject.Kind.SOURCE));
                try (Writer w=template.openWriter()) {
                    w.write("package app; public class Template {}");
                }
                System.out.println("SOURCE timestamp "+(template.getLastModified()>0));
                checkAccess(f, template);
                for (StandardLocation location : List.of(StandardLocation.NATIVE_HEADER_OUTPUT,
                        StandardLocation.CLASS_OUTPUT, StandardLocation.SOURCE_OUTPUT)) {
                    try {
                        FileObject header=f.createResource(location,"app","generated.h");
                        try (Writer writer=header.openWriter()) { writer.write(location.getName()); }
                        System.out.println("SOURCE header "+location+" "+(header.getLastModified()>0));
                    } catch (IOException ex) {
                        System.out.println("SOURCE header "+location+" "+ex.getClass().getSimpleName());
                    }
                }
                for (String name : List.of("index#part", "index?part", "index%20part")) {
                    FileObject resource=f.createResource(StandardLocation.CLASS_OUTPUT,"app",name);
                    var uri=resource.toUri();
                    System.out.println("SOURCE path "+name+" "+uri.getPath().endsWith("/app/"+name)
                        +" "+uri.getQuery()+" "+uri.getFragment());
                }
                Writer open=f.createSourceFile("app.Unfinished").openWriter();
                open.write("package app; public class Unfinished {}");
                open.flush();
                try (Writer w=f.createSourceFile("app.First").openWriter()) {
                    w.write("package app; public class First {}");
                }
            }
            if (env.processingOver()) {
                try (Writer w=f.createSourceFile("app.Last").openWriter()) {
                    w.write("package app; public class Last {}");
                }
            }
        } catch (IOException e) { throw new RuntimeException(e); }
        return true;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 25 -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac -J-Duser.language=en -Xlint:-options --release "$release" -processorpath "$base.jar" \
    -processor probe.Check -d reference -s generated -h ref-headers src/main/java/app/Main.java >ref.log 2>&1 || { cat ref.log; exit 1; }
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release","-h","headers"]},
 "processors":["probe.Check"],"buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline --with-sources >actual.log 2>&1 || { cat actual.log; exit 1; }
grep '^SOURCE ' ref.log >expected
grep '^SOURCE ' actual.log >actual
diff -u expected actual
cmp ref-headers/app/generated.h headers/app/generated.h
unzip -p build/app.jar app/generated.h | cmp reference/app/generated.h -
(cd reference && find app -name '*.class' | sort) >expected
jar tf build/app.jar | grep '\.class$' | sort >actual
diff -u expected actual
sed 's/\.class$/.java/' expected >expected.sources
jar tf build/app-sources.jar | grep '\.java$' | sort >actual.sources
diff -u expected.sources actual.sources
for unit in First Last; do
    unzip -p build/app-sources.jar "app/$unit.java" | cmp "generated/app/$unit.java" -
done
echo "PASS Filer source selection and source attachment --release $release"
