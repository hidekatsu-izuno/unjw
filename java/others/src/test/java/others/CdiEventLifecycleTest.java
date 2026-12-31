// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.spi.*;
import jakarta.enterprise.inject.spi.configurator.ObserverMethodConfigurator;
import jakarta.enterprise.invoke.Invoker;
import org.jboss.weld.bootstrap.events.configurator.ObserverMethodConfiguratorImpl;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiEventLifecycleTest {
    public record Notice(List<String> events) {
        Notice() { this(new ArrayList<>()); }
    }

    @Dependent public static class Inbox {
        public void reject(@Observes Notice value) { throw new AssertionError("vetoed"); }
        public void replace(@Observes Notice value) { throw new AssertionError("replaced"); }
        public void retain(@Observes Notice value) { value.events().add("retained"); }
        public String format(String value) { return "[" + value + "]"; }
    }

    public static class Routes implements Extension {
        final Set<String> original = new HashSet<>();
        final List<Extension> sources = new ArrayList<>();
        Invoker<Inbox, ?> formatter;

        public void prepare(@Observes ProcessManagedBean<Inbox> event) {
            var method = event.getAnnotatedBeanClass().getMethods().stream()
                    .filter(m -> m.getJavaMember().getName().equals("format")).findFirst().orElseThrow();
            formatter = event.createInvoker(method).build();
        }

        public void observe(@Observes ProcessObserverMethod<Notice, Inbox> event) {
            var method = event.getAnnotatedMethod();
            if (method == null) return;
            var name = method.getJavaMember().getName();
            original.add(name);
            assertEquals(Notice.class, event.getObserverMethod().getObservedType());
            switch (name) {
                case "reject" -> event.veto();
                case "retain" -> event.configureObserverMethod().priority(200);
                case "replace" -> {
                    var builder = new ObserverMethodConfiguratorImpl<Notice>(this);
                    ObserverMethodConfigurator<Notice> config = builder;
                    config.read(method).priority(100).notifyWith(ctx -> ctx.getEvent().events().add("replacement"));
                    event.setObserverMethod(builder.complete());
                }
                default -> throw new AssertionError(name);
            }
        }

        public void add(@Observes AfterBeanDiscovery event) {
            ObserverMethodConfigurator.EventConsumer<Notice> recorder =
                    ctx -> ctx.getEvent().events().add("configured");
            event.<Notice>addObserverMethod().beanClass(Routes.class).observedType(Notice.class)
                    .priority(300).notifyWith(ctx -> recorder.accept(ctx));
            var builder = new ObserverMethodConfiguratorImpl<Notice>(this);
            builder.beanClass(Routes.class).observedType(Notice.class).priority(400)
                    .notifyWith(ctx -> ctx.getEvent().events().add("direct"));
            event.addObserverMethod(builder.complete());
        }

        public void identify(@Observes ProcessSyntheticObserverMethod<Notice, ?> event) {
            sources.add(event.getSource());
        }
    }

    @Test void extensionVetoReplacementAndPriorityDetermineTheDeliveryOrder() {
        var routes = new Routes();
        try (var deployment = new CdiDeployment(routes, Inbox.class)) {
            var notice = new Notice();
            deployment.manager.getEvent().fire(notice);
            assertEquals(Set.of("reject", "replace", "retain"), routes.original);
            assertEquals(List.of("replacement", "retained", "configured", "direct"), notice.events());
            assertEquals(List.of(routes, routes), routes.sources);
        }
    }

    @Test void invokerBuiltDuringDiscoveryUsesSuppliedInstanceAndArguments() throws Exception {
        var routes = new Routes();
        try (var deployment = new CdiDeployment(routes, Inbox.class)) {
            var inbox = deployment.manager.createInstance().select(Inbox.class).get();
            assertEquals("[hello]", routes.formatter.invoke(inbox, new Object[]{"hello"}));
            assertThrows(ClassCastException.class, () -> routes.formatter.invoke(inbox, new Object[]{42}));
        }
    }
}
