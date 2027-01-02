#!/usr/bin/env bash
# The reference process uses Weld. The WAR has no container or CDI API jars.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
legacy="${UNJW_TOMCAT9:-$repo/org/apache/tomcat/embed/tomcat-embed-core/9.0.118/tomcat-embed-core-9.0.118.jar}"
legacy+=":${UNJW_CDI2:-$repo/javax/enterprise/cdi-api/2.0.SP1/cdi-api-2.0.SP1.jar}"
legacy+=":$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
legacy+=":$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/Reference.java" <<'JAVA'
import org.jboss.weld.environment.se.Weld;
import org.jboss.weld.context.bound.BoundSessionContext;
import java.util.HashMap;
import jakarta.enterprise.context.control.RequestContextController;
import probe.ServletCdiProbe;
class Reference {
    static void destroy(BoundSessionContext sessions, HashMap<String, Object> data) {
        sessions.associate(data);
        sessions.activate();
        sessions.invalidate();
        sessions.deactivate();
        sessions.dissociate(data);
    }
    public static void main(String[] args) {
        Weld weld = new Weld().disableDiscovery().addBeanClasses(ServletCdiProbe.class,
                ServletCdiProbe.Scalars.class, ServletCdiProbe.ScalarSites.class,
                ServletCdiProbe.Cleanup.class, ServletCdiProbe.MeterPart.class, ServletCdiProbe.RequestMeters.class,
                ServletCdiProbe.Ingredients.class, ServletCdiProbe.Products.class,
                ServletCdiProbe.Preferred.class, ServletCdiProbe.Regional.class,
                ServletCdiProbe.Regular.class, ServletCdiProbe.Disabled.class,
                ServletCdiProbe.Fallback.class, ServletCdiProbe.Lower.class,
                ServletCdiProbe.Winner.class, ServletCdiProbe.Restricted.class,
                ServletCdiProbe.Plain.class, ServletCdiProbe.East.class, ServletCdiProbe.West.class,
                ServletCdiProbe.DispatchState.class, ServletCdiProbe.RequestState.class, ServletCdiProbe.AppState.class,
                ServletCdiProbe.Temporary.class,
                ServletCdiProbe.SessionState.class, ServletCdiProbe.Tool.class, ServletCdiProbe.Part.class,
                ServletCdiProbe.Hidden.class, excluded.Hidden.class);
        try (var context = weld.initialize()) {
            var instances = context.select(ServletCdiProbe.class);
            ServletCdiProbe app = instances.get();
            var requests = context.select(RequestContextController.class).get();
            var sessions = context.select(BoundSessionContext.class).get();
            var first = new HashMap<String, Object>();
            var second = new HashMap<String, Object>();
            var replacement = new HashMap<String, Object>();
            var afterTimeout = new HashMap<String, Object>();
            int visits = 0;
            for (var data : java.util.List.of(first, second, first, first, replacement, afterTimeout)) {
                sessions.associate(data);
                sessions.activate();
                requests.activate();
                try { app.begin(); System.out.println(app.result()); }
                finally {
                    requests.deactivate();
                    sessions.deactivate();
                    sessions.dissociate(data);
                }
                if (data == first && ++visits == 3) destroy(sessions, first);
                if (data == replacement) destroy(sessions, replacement);
            }
            destroy(sessions, second);
            destroy(sessions, afterTimeout);
            instances.destroy(app);
        }
    }
}
JAVA
for namespace in jakarta javax mixed; do
    classes="$work/$namespace/WEB-INF/classes"
    cp="$tomcat:$weld"
    api=$namespace
    if [[ $namespace == mixed ]]; then
        # Jakarta Servlet and Inject consume beans declared with the legacy CDI API.
        api=javax
        cp="$cp:$legacy"
        sed 's/^import jakarta\.enterprise\./import javax.enterprise./' \
            tests/fixtures/ServletCdiProbe.java >"$work/ServletCdiProbe.java"
    else
        if [[ $namespace == javax ]]; then cp=$legacy; fi
        sed "s/^import jakarta\./import $namespace./" tests/fixtures/ServletCdiProbe.java >"$work/ServletCdiProbe.java"
    fi
    cat >"$work/Hidden.java" <<JAVA
package excluded;
@$api.enterprise.context.Dependent
public class Hidden implements probe.ServletCdiProbe.Service {
    public String id() { return "vetoed package"; }
}
JAVA
    echo "@$api.enterprise.inject.Vetoed package excluded;" >"$work/package-info.java"
    javac --release 17 -cp "$cp" -d "$classes" "$work/ServletCdiProbe.java" "$work/Hidden.java" "$work/package-info.java"
    if [[ $namespace == jakarta ]]; then
        javac -cp "$classes:$cp" -d "$work/ref" "$work/Reference.java"
        java -cp "$work/ref:$classes:$cp" Reference >"$work/expected"
        grep -Fxq cdi-context-true "$work/expected"
        grep -Fxq cdi-provider-true "$work/expected"
    fi
    jar cf "$work/app.war" -C "$work/$namespace" .
    "$cli" wasm "$work/app.war" -o "$work/app.wasm"
    "$cli" wasm --wasi-http-component "$work/app.war" -o "$work/app.component.wasm"
    for artifact in app.wasm app.component.wasm; do
        python3 tests/fixtures/serve_injection.py "$cli" "$work/$artifact" a=/async b=/ a=/rotate a=/invalidate a=/timeout a=/expired >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS ServletCdiProbe ($namespace, $artifact)"
    done
done

# The dependent argument belongs to the request product even when its
# declaring bean outlives it. Weld SE 6.0.3.Final retains this argument for
# an application-scoped declaring bean, so assert the lifecycle directly.
classes="$work/jakarta/WEB-INF/classes"
sed 's/@Dependent public static class RequestMeters/@ApplicationScoped public static class RequestMeters/' \
    tests/fixtures/ServletCdiProbe.java >"$work/ServletCdiProbe.java"
javac --release 17 -cp "$tomcat:$weld" -d "$classes" "$work/ServletCdiProbe.java"
jar cf "$work/lifetime.war" -C "$work/jakarta" .
"$cli" wasm "$work/lifetime.war" -o "$work/lifetime.wasm"
python3 tests/fixtures/serve_injection.py "$cli" "$work/lifetime.wasm" a=/ a=/ >"$work/actual"
sed -n '1,2p' "$work/actual" | cut -d/ -f1 >"$work/counters"
printf '%s\n' '10:1:2:10:0:rejected' '20:1:2:20:1:rejected' | diff -u - "$work/counters"
echo "PASS request product cleanup with application-scoped declaring bean"

# A single bean cannot declare both scopes.
sed '/public static class Tool/i\    @jakarta.inject.Singleton' \
    tests/fixtures/ServletCdiProbe.java >"$work/ServletCdiProbe.java"
classes="$work/jakarta/WEB-INF/classes"
javac --release 17 -cp "$tomcat:$weld" -d "$classes" "$work/ServletCdiProbe.java"
jar cf "$work/conflicting.war" -C "$work/jakarta" .
if "$cli" wasm "$work/conflicting.war" -o "$work/conflicting.wasm" 2>"$work/error"; then
    echo "unexpected success for conflicting injection scopes" >&2
    exit 1
fi
grep -F 'conflicting injection scopes on probe/ServletCdiProbe$Tool' "$work/error"

# Compare deployment errors before serving requests.
for point in bean field constructor initializer tied disabled duplicate-producer missing-producer boxed-duplicate number orphan-disposer duplicate-disposer multiple-disposed; do
    case "$point" in
        bean)
            edit='s/class SessionState implements java.io.Serializable/class SessionState/'
            expected='session bean probe/ServletCdiProbe$SessionState must implement java.io.Serializable'
            weld_error=WELD-000072 ;;
        field) edit='s/transient Temporary retained/Temporary retained/' ;;
        constructor) edit='/@Inject SessionState(/s/@TransientReference //' ;;
        initializer) edit='/@Inject void configure(/s/@TransientReference //' ;;
        orphan-disposer)
            edit='s/@Disposes @Region("counter")/@Disposes @Region("missing")/'
            expected='unmatched disposer probe/ServletCdiProbe$Scalars.disposeCounter'
            weld_error=WELD-001424 ;;
        duplicate-disposer)
            edit='/static void disposeCounter/a\        static void duplicate(@Disposes @Region("counter") int n) {}'
            expected='multiple disposers for probe/ServletCdiProbe$Scalars.counter'
            weld_error=WELD-000077 ;;
        multiple-disposed)
            edit='s/dispose(Cleanup cleanup/dispose(@Disposes Cleanup cleanup/'
            expected='multiple @Disposes parameters in probe/ServletCdiProbe$RequestMeters.dispose'
            weld_error=WELD-000066 ;;
        boxed-duplicate)
            edit='/@Produces static int size/a\        @Produces static Integer sizeToo() { return 7; }'
            expected='ambiguous injection for java/lang/Integer'
            weld_error=WELD-001409 ;;
        number)
            edit='/@Inject ScalarSites scalars;/a\    @Inject Number unsupported;'
            expected='unsatisfied injection for java/lang/Number'
            weld_error=WELD-001408 ;;
        duplicate-producer)
            edit='/static final String PREFIX/a\        @Produces @Region("base") static String duplicate() { return "duplicate"; }'
            expected='ambiguous injection for java/lang/String'
            weld_error=WELD-001409 ;;
        missing-producer)
            edit='s/@Region("label") String label/@Region("missing") String label/'
            expected='unsatisfied injection for java/lang/String'
            weld_error=WELD-001408 ;;
        tied)
            edit='s/@Preferred @Priority(20)/@Preferred @Priority(80)/'
            expected='ambiguous injection for probe/ServletCdiProbe$Action'
            weld_error=WELD-001409 ;;
        disabled)
            edit='s/@Inject Action action;/@Inject Disabled action;/'
            expected='unsatisfied injection for probe/ServletCdiProbe$Disabled'
            weld_error=WELD-001408 ;;
    esac
    if [[ $point == field || $point == constructor || $point == initializer ]]; then
        expected='session dependency probe/ServletCdiProbe$Temporary must implement java.io.Serializable'
        weld_error=WELD-001413
    fi
    sed "$edit" tests/fixtures/ServletCdiProbe.java >"$work/ServletCdiProbe.java"
    javac --release 17 -cp "$tomcat:$weld" -d "$classes" "$work/ServletCdiProbe.java"
    if java -cp "$work/ref:$classes:$tomcat:$weld" Reference >"$work/weld-error" 2>&1; then
        echo "Weld accepted invalid CDI $point" >&2
        exit 1
    fi
    grep -Fq "$weld_error" "$work/weld-error"
    jar cf "$work/invalid.war" -C "$work/jakarta" .
    if "$cli" wasm "$work/invalid.war" -o "$work/invalid.wasm" 2>"$work/error"; then
        echo "unjw accepted invalid CDI $point" >&2
        exit 1
    fi
    grep -F "$expected" "$work/error"
    echo "PASS invalid CDI $point"
done
