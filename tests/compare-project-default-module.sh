#!/usr/bin/env bash
# Verify Filer fallback and precedence in a multi-module source tree.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty
for module in left right; do
    dir=src/main/java/$module
    mkdir -p "$dir/$module"
    echo "module $module {}" >"$dir/module-info.java"
    echo "package $module; public class App {}" >"$dir/$module/App.java"
done
echo from-left >src/main/java/left/left/input.txt
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.tools.StandardLocation;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    boolean done;
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment env) {
        if (done || env.processingOver()) return true;
        done=true;
        Filer filer=processingEnv.getFiler();
        try {
            for (String target : List.of("fresh.NewType","right.Inferred","right/other.Explicit")) {
                String name=target.substring(target.indexOf('/')+1);
                int dot=name.lastIndexOf('.');
                try (var out=filer.createSourceFile(target).openWriter()) {
                    out.write("package "+name.substring(0,dot)+"; public class "+name.substring(dot+1)+" {}");
                }
            }
            var input=filer.getResource(StandardLocation.MODULE_SOURCE_PATH,"left","input.txt");
            try (var out=filer.createResource(StandardLocation.CLASS_OUTPUT,"assets","copy.txt").openWriter()) {
                out.write(input.getCharContent(false).toString());
            }
        } catch (java.io.IOException ex) { throw new RuntimeException(ex); }
        return true;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac --release 25 -proc:none -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac --release "$release" --module-source-path src/main/java --default-module-for-created-files left \
    -processorpath "$base.jar" -processor probe.Check -d ref src/main/java/*/module-info.java src/main/java/*/*/*.java
option='"--default-module-for-created-files","left"'
if ((release >= 21)); then option='"--default-module-for-created-files=left"'; fi
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release","--module-source-path","src/main/java",$option]},
 "processors":["probe.Check"],"buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline
jar tf build/app.jar >entries
for entry in left/fresh/NewType.class right/right/Inferred.class right/other/Explicit.class left/assets/copy.txt; do
    test -s "ref/$entry"
    grep -Fxq "$entry" entries
done
unzip -p build/app.jar left/assets/copy.txt | cmp ref/left/assets/copy.txt -
echo "PASS default module for created files --release $release"
