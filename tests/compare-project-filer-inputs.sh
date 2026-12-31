#!/usr/bin/env bash
# javac is only the reference and fixture builder. The tested CLI has no JDK.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-25}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p src/main/java/app repo/probe/tools/1 empty libsrc/lib/api libs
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
    void resource(StandardLocation loc,String pkg,String file) {
        try {
            FileObject input=processingEnv.getFiler().getResource(loc,pkg,file);
            if (file.equals("Service.class")) {
                System.out.println("INPUT java "+(input instanceof JavaFileObject));
                System.out.println("INPUT timestamp "+(input.getLastModified()>0));
                for (int op=0;op<2;op++) {
                    try {
                        if (op==0) input.openOutputStream(); else input.openWriter();
                        throw new AssertionError("writable input");
                    } catch (IllegalStateException ex) {
                        System.out.println("INPUT access "+op+" "+ex.getMessage());
                    }
                }
                System.out.println("INPUT delete "+input.delete());
            }
            try (InputStream in=input.openInputStream()) {
                System.out.println("INPUT "+loc+" "+pkg+" "+file+" "+in.read());
            }
        } catch (Exception ex) {
            String detail=ex instanceof FilerException || ex instanceof FileNotFoundException ? " "+ex.getMessage() : "";
            System.out.println("INPUT "+loc+" "+pkg+" "+file+" "+ex.getClass().getSimpleName()+detail);
        }
    }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        if (env.processingOver()) return true;
        resource(StandardLocation.PATCH_MODULE_PATH,"library/lib.api","patch.txt");
        resource(StandardLocation.PATCH_MODULE_PATH,"library/lib.api","data.txt");
        resource(StandardLocation.MODULE_PATH,"library/lib.api","patch.txt");
        resource(StandardLocation.MODULE_PATH,"library/lib.api","data.txt");
        resource(StandardLocation.MODULE_PATH,"library/lib.api","Service.class");
        resource(StandardLocation.MODULE_PATH,"library/","module-info.class");
        resource(StandardLocation.MODULE_PATH,"missing/lib.api","data.txt");
        resource(StandardLocation.MODULE_PATH,"lib.api","data.txt");
        resource(StandardLocation.SYSTEM_MODULES,"java.base/java.lang","String.class");
        resource(StandardLocation.PLATFORM_CLASS_PATH,"java.lang","String.class");
        resource(StandardLocation.UPGRADE_MODULE_PATH,"library/lib.api","data.txt");
        resource(StandardLocation.ANNOTATION_PROCESSOR_MODULE_PATH,"library/lib.api","data.txt");
        resource(StandardLocation.CLASS_PATH,"lib.api","data.txt");
        resource(StandardLocation.CLASS_PATH,"","absent.txt");
        resource(StandardLocation.SOURCE_PATH,"lib.api","absent.txt");
        resource(StandardLocation.CLASS_PATH,"probe","data.txt");
        resource(StandardLocation.ANNOTATION_PROCESSOR_PATH,"probe","data.txt");
        resource(StandardLocation.ANNOTATION_PROCESSOR_PATH,"probe","missing.txt");
        resource(StandardLocation.ANNOTATION_PROCESSOR_PATH,"lib.api","Service.class");
        var el=processingEnv.getElementUtils();
        var type=el.getTypeElement(el.getModuleElement("library"),"lib.api.Service");
        try (var in=el.getFileObjectOf(type).openInputStream()) {
            System.out.println("INPUT element "+in.read());
        } catch (IOException e) { throw new RuntimeException(e); }
        return true;
    }
}
JAVA
echo 'module library { exports lib.api; }' >libsrc/module-info.java
echo 'package lib.api; public class Service {}' >libsrc/lib/api/Service.java
javac --release "$release" -proc:none -d library libsrc/module-info.java libsrc/lib/api/Service.java
echo 'library' >library/lib/api/data.txt
jar cf libs/other-name.jar -C library .
echo 'module sample { requires library; }' >src/main/java/module-info.java
echo 'package app; public class App { lib.api.Service service; }' >src/main/java/app/App.java
base=repo/probe/tools/1/tools-1
javac -proc:none --release 25 -d tools Check.java
mkdir -p tools/META-INF/versions/11/probe
echo 'base' >tools/probe/data.txt
echo 'versioned' >tools/META-INF/versions/11/probe/data.txt
echo 'Multi-Release: true' >manifest
jar cfm "$base.jar" manifest -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
mkdir -p patch/lib/api
echo "patched" >patch/lib/api/patch.txt
jar cf patch.jar -C patch .
status=0
for path in libs library; do
    echo "Module path $path"
    overlay=patch
    if [[ $path == library ]]; then overlay=patch.jar; fi
    javac --release "$release" -cp "$base.jar" --module-path "$path" --patch-module library=$overlay -processorpath "$base.jar" -processor probe.Check -d reference src/main/java/module-info.java src/main/java/app/App.java >expected
    cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release","--module-path","$path","--patch-module","library=$overlay"]},
 "processors":["probe.Check"],
  "buildDependencies":{"probe:tools":{"version":"1","scope":"provided"}},
 "build":{"repositories":["repo"]}}
JSON
    PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
    grep '^INPUT ' actual >log
    diff -u expected log || status=1
done
if (( status )); then exit "$status"; fi
echo "PASS modular and multi-release processor inputs --release $release"
