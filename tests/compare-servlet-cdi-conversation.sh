#!/usr/bin/env bash
# Compare two independent HTTP sessions against Weld's bound conversation contexts.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
weld=${UNJW_WELD:-$repo/org/jboss/weld/se/weld-se-shaded/6.0.3.Final/weld-se-shaded-6.0.3.Final.jar}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
legacy="${UNJW_CDI2:-$repo/javax/enterprise/cdi-api/2.0.SP1/cdi-api-2.0.SP1.jar}"
legacy+=":$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
legacy+=":$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
requests=('A=/start' 'A=/resume?cid=alpha' 'A=/fresh' 'B=/start'
          'A=/duplicate' 'A=/generated' 'A=POST /resume cid=alpha'
          'A=/async?cid=alpha'
          'A=/fresh?cid=alpha&conversationPropagation=none'
          'A=/end?cid=alpha' 'A=/missing?cid=alpha' 'B=/end?cid=alpha' 'A=/fresh' 'A=/destroy')
cat >"$work/Reference.java" <<'JAVA'
import java.util.HashMap;
import java.util.Map;
import org.jboss.weld.context.bound.BoundConversationContext;
import org.jboss.weld.context.bound.BoundRequestContext;
import org.jboss.weld.context.bound.BoundSessionContext;
import org.jboss.weld.context.bound.MutableBoundRequest;
import org.jboss.weld.environment.se.Weld;
import probe.ServletCdiConversationProbe;

class Reference {
    public static void main(String[] args) {
        Weld weld = new Weld().disableDiscovery().addBeanClasses(
                ServletCdiConversationProbe.class, ServletCdiConversationProbe.Counter.class,
                ServletCdiConversationProbe.Child.class, ServletCdiConversationProbe.App.class,
                ServletCdiConversationProbe.User.class, ServletCdiConversationProbe.Maker.class);
        try (var container = weld.initialize()) {
            var app = container.select(ServletCdiConversationProbe.class).get();
            var conversation = container.select(BoundConversationContext.class).get();
            var session = container.select(BoundSessionContext.class).get();
            var request = container.select(BoundRequestContext.class).get();
            Map<String, Map<String,Object>> clients = new HashMap<>();
            for (String target : args) {
                String[] parts = target.split("=", 2);
                String requestPath = parts[1].replaceFirst("^POST ", "").replace(" ", "?");
                String[] uri = requestPath.split("\\?cid=", 2);
                String id = uri.length == 2 && !uri[1].endsWith("&conversationPropagation=none") ? uri[1] : null;
                var saved = clients.computeIfAbsent(parts[0], k -> new HashMap<>());
                var attrs = new HashMap<String,Object>();
                var bound = new MutableBoundRequest(attrs, saved);
                session.associate(saved);
                request.associate(attrs);
                conversation.associate(bound);
                session.activate();
                request.activate();
                try {
                    conversation.activate(id);
                    if (uri[0].equals("/async")) {
                        // Model both servlet invocations in the same bound context.
                        app.result("/async");
                        System.out.println(app.result("/resume"));
                    } else {
                        System.out.println(app.result(uri[0]));
                    }
                } catch (jakarta.enterprise.context.NonexistentConversationException expected) {
                    if (!uri[0].equals("/missing")) throw expected;
                    System.out.println("missing");
                } finally {
                    conversation.invalidate();
                    conversation.deactivate();
                    request.invalidate();
                    request.deactivate();
                    session.deactivate();
                    conversation.dissociate(bound);
                    request.dissociate(attrs);
                    session.dissociate(saved);
                }
            }
        }
    }
}
JAVA
for ns in jakarta javax; do
    classes="$work/$ns/WEB-INF/classes"
    cp="$tomcat:$weld"
    if [[ $ns == javax ]]; then cp="$tomcat:$legacy:$weld"; fi
    sed "/^import jakarta.servlet/b; s/jakarta\./$ns./g" tests/fixtures/ServletCdiConversationProbe.java >"$work/ServletCdiConversationProbe.java"
    if [[ $ns == javax ]]; then
        sed -i '/BEGIN CDI 4/,/END CDI 4/d' "$work/ServletCdiConversationProbe.java"
    fi
    javac --release 17 -cp "$cp" -d "$classes" "$work/ServletCdiConversationProbe.java"
    if [[ $ns == jakarta ]]; then
        javac --release 17 -cp "$classes:$cp" -d "$work/ref" "$work/Reference.java"
        java -cp "$work/ref:$classes:$cp" Reference "${requests[@]}" >"$work/reference"
    fi
    jar cf "$work/conversation.war" -C "$work/$ns" .
    "$cli" wasm "$work/conversation.war" -o "$work/conversation.wasm"
    python3 tests/fixtures/serve_injection.py "$cli" "$work/conversation.wasm" "${requests[@]}" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS $ns CDI conversations"
done

# Conversation scope is passivating, including transient conversations.
for invalid in bean dependency; do
    classes="$work/$invalid/WEB-INF/classes"
    if [[ $invalid == bean ]]; then
        sed 's/class Counter implements Serializable/class Counter/' tests/fixtures/ServletCdiConversationProbe.java >"$work/ServletCdiConversationProbe.java"
        expected='conversation bean probe/ServletCdiConversationProbe$Counter must implement java.io.Serializable'
    else
        sed '/public static class Counter implements Serializable {/a\        @Inject Helper dependency;
             /@ConversationScoped/i\    @Dependent public static class Helper {}
        ' tests/fixtures/ServletCdiConversationProbe.java >"$work/ServletCdiConversationProbe.java"
        expected='conversation dependency probe/ServletCdiConversationProbe$Helper must implement java.io.Serializable'
    fi
    javac --release 17 -cp "$tomcat:$weld" -d "$classes" "$work/ServletCdiConversationProbe.java"
    jar cf "$work/bad.war" -C "$work/$invalid" .
    if "$cli" wasm "$work/bad.war" -o "$work/bad.wasm" 2>"$work/errors"; then
        echo "Accepted a non-serializable conversation $invalid" >&2
        exit 1
    fi
    grep -Fq "$expected" "$work/errors" || { cat "$work/errors" >&2; exit 1; }
    echo "PASS rejected non-serializable conversation $invalid"
done
