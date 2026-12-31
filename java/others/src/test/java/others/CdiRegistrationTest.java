// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.util.*;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.*;
import jakarta.enterprise.inject.build.compatible.spi.*;
import jakarta.inject.*;
import org.jboss.weld.lite.extension.translator.LiteExtensionTranslator;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiRegistrationTest {
    @Stereotype @Named @Dependent @Retention(RetentionPolicy.RUNTIME)
    public @interface Component {}

    @Qualifier @Retention(RetentionPolicy.RUNTIME)
    public @interface Local {}

    public static class Ticket {
        final List<String> steps = new ArrayList<>();
    }

    @Component
    public static class Desk {
        @Produces @Local Ticket issue() {
            var ticket = new Ticket();
            ticket.steps.add("issued");
            return ticket;
        }
        void record(@Observes @Local Ticket ticket) { ticket.steps.add("recorded"); }
        void release(@Disposes @Local Ticket ticket) { ticket.steps.add("released"); }
    }

    @others.se.Service.Logged @jakarta.interceptor.Interceptor @jakarta.annotation.Priority(1200)
    public static class Audit {
        @jakarta.interceptor.AroundInvoke
        public Object addPrefix(jakarta.interceptor.InvocationContext call) throws Exception {
            return "audited:" + call.proceed();
        }
    }

    @Dependent
    public static class Client {
        @others.se.Service.Logged public String status() { return ticket.steps.getFirst(); }
        @Inject @Local Ticket ticket;
        @Inject jakarta.enterprise.event.Event<Ticket> events;
        void record() { events.select(DeskLabel.class.getAnnotation(Local.class)).fire(ticket); }
    }

    @Local static class DeskLabel {}

    public record Route(String text) {}

    public static class CreateRoute implements SyntheticBeanCreator<Route> {
        public Route create(Instance<Object> lookup, Parameters params) {
            return new Route(params.get("path", String.class));
        }
    }

    public static class Discover implements BuildCompatibleExtension {
        private String producer, consumer, observer, disposer, desk;
        private boolean synthesized, registered;

        @Discovery
        public void discover(ScannedClasses classes) {
            InvocationEvidence.observed(BuildCompatibleExtension.class, this);
            classes.add(Desk.class.getName());
        }

        @Validation
        public void validate(Messages messages) {
            if (!synthesized || !registered || desk == null) messages.error("missing desk route");
        }

        @Registration(types = Ticket.class)
        public void ticket(BeanInfo bean) {
            if (!bean.isProducerMethod() || bean.qualifiers().stream()
                    .noneMatch(q -> q.name().equals(Local.class.getName()))) return;
            producer = bean.producerMethod().name();
            DisposerInfo cleanup = bean.disposer();
            if (cleanup != null && cleanup.disposedParameter().type().asClass().declaration().name()
                    .equals(Ticket.class.getName())) disposer = cleanup.disposerMethod().name();
        }

        @Registration(types = Audit.class)
        public void interceptor(BeanInfo bean) {
            var info = bean.asInterceptor();
            registered = true;
            assertSame(info, info.asInterceptor());
            assertTrue(info.intercepts(jakarta.enterprise.inject.spi.InterceptionType.AROUND_INVOKE));
            assertFalse(info.intercepts(jakarta.enterprise.inject.spi.InterceptionType.POST_CONSTRUCT));
            assertTrue(info.interceptorBindings().stream()
                    .anyMatch(b -> b.name().equals(others.se.Service.Logged.class.getName())));
        }

        @Registration(types = Desk.class)
        public void desk(BeanInfo bean) {
            for (var stereotype : bean.stereotypes()) {
                if (stereotype.isNamed() && !stereotype.isAlternative() && stereotype.priority() == null
                        && stereotype.interceptorBindings().isEmpty() && stereotype.defaultScope() != null)
                    desk = bean.name();
            }
        }

        @Registration(types = Client.class)
        public void client(BeanInfo bean) {
            if (bean.types().stream().noneMatch(t -> t.isClass()
                    && t.asClass().declaration().name().equals(Client.class.getName()))) return;
            for (InjectionPointInfo point : bean.injectionPoints()) {
                if (!point.type().isClass() || point.qualifiers().stream()
                        .noneMatch(q -> q.name().equals(Local.class.getName()))) continue;
                consumer = point.declaration().asField().name();
            }
        }

        @Registration(types = Ticket.class)
        public void listen(ObserverInfo info) {
            if (info.qualifiers().stream().anyMatch(q -> q.name().equals(Local.class.getName())))
                observer = info.observerMethod().name();
        }

        @Synthesis
        public void route(SyntheticComponents components, Types types) {
            String path = String.join("/", desk, producer, consumer, observer, disposer);
            components.addBean(Route.class).type(types.of(Route.class).asClass().declaration())
                    .scope(Dependent.class).withParam("path", path).createWith(CreateRoute.class);
            synthesized = true;
        }
    }

    @Test void generatedRouteDescribesTheResolvedProducerObserverAndDisposer() throws Exception {
        var extension = new LiteExtensionTranslator(Set.of(Discover.class), getClass().getClassLoader());
        try (var deployment = new CdiDeployment(extension, Client.class, Audit.class)) {
            InvocationEvidence.observed(Discovery.class, Discover.class.getMethod("discover", ScannedClasses.class)
                    .getAnnotation(Discovery.class));
            InvocationEvidence.observed(Synthesis.class, Discover.class.getMethod("route", SyntheticComponents.class, Types.class)
                    .getAnnotation(Synthesis.class));
            InvocationEvidence.observed(Validation.class, Discover.class.getMethod("validate", Messages.class)
                    .getAnnotation(Validation.class));
            var desk = deployment.manager.createAnnotatedType(Desk.class);
            var issue = desk.getMethods().stream().filter(m -> m.getJavaMember().getName().equals("issue"))
                    .findFirst().orElseThrow();
            InvocationEvidence.observed(Produces.class, issue.getAnnotation(Produces.class));
            var release = desk.getMethods().stream().filter(m -> m.getJavaMember().getName().equals("release"))
                    .findFirst().orElseThrow();
            InvocationEvidence.observed(Disposes.class, release.getParameters().getFirst().getAnnotation(Disposes.class));
            var instances = deployment.manager.createInstance();
            assertEquals("desk/issue/ticket/record/release", instances.select(Route.class).get().text());
            var clients = instances.select(Client.class);
            var client = clients.get();
            assertEquals("audited:issued", client.status());
            Ticket ticket = client.ticket;
            assertEquals(List.of("issued"), ticket.steps);
            client.record();
            assertEquals(List.of("issued", "recorded"), ticket.steps);
            clients.destroy(client);
            assertEquals(List.of("issued", "recorded", "released"), ticket.steps);
        }
    }
}
