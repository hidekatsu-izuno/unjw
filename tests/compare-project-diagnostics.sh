#!/usr/bin/env bash
# Match processing diagnostics, final-round state and implicit class emission.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p src/main/java/p inc/q repo/probe/tools/1 empty
echo 'package q; public class Extra {}' >inc/q/Extra.java
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.*;
import javax.lang.model.element.*;
import javax.tools.Diagnostic;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(SourceVersion.RELEASE_25)
@SupportedOptions({"warn", "class.int"})
public class Check extends AbstractProcessor {
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        System.out.println("ROUND "+env.processingOver()+" "+env.errorRaised());
        if (processingEnv.getOptions().containsKey("class.int"))
            System.out.println("ROUND option " + processingEnv.getOptions().get("class.int"));
        if (!env.processingOver() && processingEnv.getOptions().containsKey("warn"))
            processingEnv.getMessager().printMessage(Diagnostic.Kind.WARNING,"project warning");
        return true;
    }
}
JAVA
sed 's/Check/Inactive/g;s/"\*"/"p.Marker"/' Check.java >Inactive.java
sed 's/Check/Legacy/g;s/RELEASE_25/RELEASE_7/' Check.java >Legacy.java
javac -proc:none --release 25 -d tools Check.java Inactive.java Legacy.java
base=repo/probe/tools/1/tools-1
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"

summarize() {
    local log=$1 status=$2
    echo "exit $status"
    grep '^ROUND ' "$log" || :
    sed "s|^unjw\\.config\\.json: ||" "$log" | grep -Ei '^(warning|error): (Implicitly compiled files|project warning|warnings found|Supported source version|The following options were not recognized)' |
        sed -E 's/^WARNING:/warning:/;s/^ERROR:/error:/' || :
}

compare() {
    local label=$1 processor=$2 body=$3
    shift 3
    local option options= ref=0 result=0
    for option in "$@"; do options+=",\"$option\""; done
    echo "package p; public class Main { $body }" >src/main/java/p/Main.java
    # JDK 25 warns about targeting Java 8 before processing starts.
    # Keep -Werror focused on the diagnostics emitted during processing.
    javac -J-Duser.language=en -Xlint:-options --release "$release" --source-path inc -processorpath "$base.jar" \
        -processor "probe.$processor" -d "reference/$label" "$@" src/main/java/p/Main.java >ref.log 2>&1 || ref=$?
    cat >unjw.config.json <<JSON
{"project":{"name":"$label"},"compile": {"args": ["--release","$release","--source-path","inc"$options]},
 "processors":["probe.$processor"],
  "buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
    PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual.log 2>&1 || result=$?
    summarize ref.log "$ref" >expected
    summarize actual.log "$result" >actual
    diff -u expected actual || { echo "case $label"; cat ref.log actual.log; exit 1; }
    if (( ref )); then
        test ! -e "build/$label.jar"
    else
        jar tf "build/$label.jar" >entries
        grep -qx p/Main.class entries
        if [[ -f reference/$label/q/Extra.class ]]; then
            grep -qx q/Extra.class entries
        elif grep -qx q/Extra.class entries; then
            echo "unexpected implicit output for $label"
            exit 1
        fi
    fi
}
compare implicit Check 'q.Extra e;'
compare emit Check 'q.Extra e;' -implicit:class
compare omit Check 'q.Extra e;' -implicit:none
compare quiet Check 'q.Extra e;' -nowarn
compare fatal Check 'q.Extra e;' -Werror
compare inactive Inactive 'q.Extra e;'
compare userwarn Check '' -Awarn
compare userquiet Check '' -Awarn -nowarn
compare userfatal Check '' -Awarn -Werror
compare legacy Legacy ''
compare lint Check 'q.Extra e;' -Xlint:none
compare unknown Check '' -Aunused
compare inactiveoption Inactive '' -Awarn
compare keyword Check '' -Aclass.int=first -Aclass.int=second=value -Aclass.int=first
echo "PASS implicit compilation policy, processor warnings and diagnostic exit status --release $release"
