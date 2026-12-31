#!/usr/bin/env bash
# Only closed sources participate in compilation, including in the final round.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty src/main/java/p
echo 'package p; public class Main {}' >src/main/java/p/Main.java
cat >Check.java <<'JAVA'
package probe;
import java.io.*;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.SourceVersion;
import javax.lang.model.element.*;
import javax.tools.*;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment round) {
        System.out.println("ROUND "+round.processingOver()+" "+round.errorRaised());
        Filer f=processingEnv.getFiler();
        try {
            if (round.processingOver()) {
                try (Writer w=f.createSourceFile("p.Last").openWriter()) {
                    w.write("package p; public class Last {}");
                }
                f.createClassFile("p.Empty");
            } else {
                f.createClassFile("p.Z");
                Writer w=f.createSourceFile("p.A").openWriter();
                w.write("package p; public class A {}");
                w.flush();
                f.createResource(StandardLocation.CLASS_OUTPUT,"p","res").openWriter();
            }
        } catch (IOException e) { throw new RuntimeException(e); }
        return true;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
sed 's/public class Check/public class Invalid/; /@SupportedAnnotationTypes/i @SupportedOptions({"bad-name","class","valid"})' Check.java >Invalid.java
javac -proc:none --release 25 -d tools Check.java Invalid.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"

summarize() {
    echo "exit $2"
    grep '^ROUND ' "$1" || :
    sed -E 's/^unjw\.config\.json: //;s/^WARNING:/warning:/;s/^ERROR:/error:/' "$1" |
        grep -E '^(warning: |error: |.*: (ERROR|error): cannot find symbol|  symbol:|  location:)' |
        sed -E 's/^.*: (ERROR|error): cannot find symbol/error: cannot find symbol/' || :
}
compare() {
    local label=$1 ref=0 result=0 options= processor=Check
    if [[ $label == invalid ]]; then processor=Invalid; fi
    shift
    if (( $# )); then options=",\"$1\""; fi
    javac -J-Duser.language=en -Xlint:-options --release "$release" -processorpath "$base.jar" \
        -processor "probe.$processor" -d "reference/$label" -Aunused "$@" src/main/java/p/Main.java >ref.log 2>&1 || ref=$?
    cat >unjw.config.json <<JSON
{"project":{"name":"$label"},"compile": {"args": ["--release","$release","-Aunused"$options]},
 "processors":["probe.$processor"],"buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
    PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual.log 2>&1 || result=$?
    summarize ref.log "$ref" >expected
    summarize actual.log "$result" >actual
    diff -u expected actual || { cat ref.log actual.log; exit 1; }
    if (( ref )); then
        test ! -e "build/$label.jar"
    else
        (cd "reference/$label" && find p -type f ! -name '*.java' | sort) >expected
        jar tf "build/$label.jar" | grep '^p/.' | sort >actual
        diff -u expected actual
    fi
}
compare normal
compare fatal -Werror
compare quiet -nowarn
compare invalid
echo 'package p; public class Main { Last last; }' >src/main/java/p/Main.java
compare unresolved
echo "PASS final-round and unclosed Filer outputs --release $release"
