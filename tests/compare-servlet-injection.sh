#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
api="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
api+=":$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"
api+=":$repo/jakarta/inject/jakarta.inject-api/2.0.1/jakarta.inject-api-2.0.1.jar"
# Only the comparison JVM uses Spring. The WAR contains just application classes.
cp="$api"
for jar in "$repo"/org/springframework/spring-{aop,beans,context,core,expression}/7.0.9/*.jar \
           "$repo"/io/micrometer/micrometer-{commons,observation}/1.17.1/*.jar \
           "$repo"/commons-logging/commons-logging/1.3.5/*.jar; do
    cp+=":$jar"
done
cat >"$work/Reference.java" <<'JAVA'
import org.springframework.context.annotation.AnnotationConfigApplicationContext;
import org.springframework.beans.factory.config.BeanDefinition;
import org.springframework.context.annotation.Bean;
import jakarta.inject.Provider;
import java.util.List;

class Holders {
    @Bean ServletInjectionProbe.Holder<String> textHolder(
            ServletInjectionProbe.Codec<String> single, Provider<ServletInjectionProbe.Codec<List<String>>> batch) {
        return new ServletInjectionProbe.Holder<>(single, batch);
    }
    @Bean ServletInjectionProbe.Holder<Integer> numberHolder(
            ServletInjectionProbe.Codec<Integer> single, Provider<ServletInjectionProbe.Codec<List<Integer>>> batch) {
        return new ServletInjectionProbe.Holder<>(single, batch);
    }
}

class Reference {
    public static void main(String[] args) {
        try (var context = new AnnotationConfigApplicationContext()) {
            context.register(Holders.class, ServletInjectionProbe.Sequence.class, ServletInjectionProbe.class,
                    ServletInjectionProbe.Left.class, ServletInjectionProbe.Right.class,
                    ServletInjectionProbe.Backup.class, ServletInjectionProbe.Text.class,
                    ServletInjectionProbe.Number.class, ServletInjectionProbe.Texts.class,
                    ServletInjectionProbe.Numbers.class);
            context.registerBean(ServletInjectionProbe.Worker.class,
                    definition -> definition.setScope(BeanDefinition.SCOPE_PROTOTYPE));
            context.registerBean(ServletInjectionProbe.Ticket.class,
                    definition -> definition.setScope(BeanDefinition.SCOPE_PROTOTYPE));
            context.refresh();
            for (int i = 0; i < 2; i++)
                System.out.println(context.getBean(ServletInjectionProbe.class).result());
        }
    }
}
JAVA
classes="$work/app/WEB-INF/classes"
javac --release 17 -cp "$api" -d "$classes" tests/fixtures/ServletInjectionProbe.java
javac -cp "$classes:$cp" -d "$work/ref" "$work/Reference.java"
java -cp "$work/ref:$classes:$cp" Reference >"$work/expected"
for namespace in jakarta javax; do
    if [[ $namespace == javax ]]; then
        legacy="$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
        legacy+=":$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
        legacy+=":${UNJW_TOMCAT9:-$repo/org/apache/tomcat/embed/tomcat-embed-core/9.0.118/tomcat-embed-core-9.0.118.jar}"
        sed 's/^import jakarta\./import javax./' tests/fixtures/ServletInjectionProbe.java >"$work/ServletInjectionProbe.java"
        javac --release 17 -cp "$legacy" -d "$classes" "$work/ServletInjectionProbe.java"
    fi
    jar cf "$work/app.war" -C "$work/app" .
    "$cli" wasm "$work/app.war" -o "$work/app.wasm"
    "$cli" wasm --wasi-http-component "$work/app.war" -o "$work/app.component.wasm"
    for artifact in app.wasm app.component.wasm; do
        python3 tests/fixtures/serve_injection.py "$cli" "$work/$artifact" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS ServletInjectionProbe ($namespace, $artifact)"
    done
done

# Cycles and ambiguous interfaces must fail at link time.
for failure in circular ambiguous unsatisfied raw qualifier generic wildcard invariant lower; do
    classes="$work/$failure/WEB-INF/classes"
    if [[ $failure == circular ]]; then
        extra='@Inject Worker cycle;'
    elif [[ $failure == wildcard ]]; then
        extra='@Inject Codec<?> ambiguous;'
    elif [[ $failure == invariant ]]; then
        extra='@Inject Codec<java.util.List<java.lang.Number>> missing;'
    elif [[ $failure == lower ]]; then
        extra='@Inject Provider<Codec<? super java.lang.Number>> missing;'
    elif [[ $failure == generic ]]; then
        extra='@Inject Provider<Codec<Long>> missing;'
    elif [[ $failure == qualifier ]]; then
        extra='@Inject @Channel(region="missing") Label missing;'
    elif [[ $failure == raw ]]; then
        extra='@Inject Provider raw;'
    elif [[ $failure == unsatisfied ]]; then
        extra='@Inject @Named("unknown") Label missing;'
    else
        extra='static class Other implements Counter { public int next() { return 0; } }'
    fi
    sed "/public static class Worker {/a\        $extra" tests/fixtures/ServletInjectionProbe.java >"$work/ServletInjectionProbe.java"
    javac --release 17 -cp "$api" -d "$classes" "$work/ServletInjectionProbe.java"
    jar cf "$work/app.war" -C "$work/$failure" .
    if "$cli" wasm "$work/app.war" -o "$work/app.wasm" 2>"$work/error"; then
        echo "unexpected success for $failure injection" >&2
        exit 1
    fi
    message="$failure injection"
    case $failure in
        wildcard) message="ambiguous injection" ;;
        generic|qualifier|invariant|lower) message="unsatisfied injection" ;;
    esac
    if [[ $failure == raw ]]; then message="Provider injection requires a generic signature"; fi
    grep -F "$message" "$work/error" || { cat "$work/error" >&2; exit 1; }
done
