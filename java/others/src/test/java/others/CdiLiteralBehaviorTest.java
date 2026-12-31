// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.util.*;
import jakarta.enterprise.context.*;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.event.Startup;
import jakarta.enterprise.event.Shutdown;
import jakarta.enterprise.inject.*;
import jakarta.enterprise.inject.literal.*;
import jakarta.enterprise.inject.spi.*;
import jakarta.enterprise.util.*;
import jakarta.inject.Named;
import jakarta.inject.Inject;
import jakarta.inject.Singleton;
import jakarta.inject.Qualifier;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;

public class CdiLiteralBehaviorTest {
    @ApplicationScoped public static class Shared {}
    @RequestScoped public static class Request {}
    @SessionScoped public static class Session implements java.io.Serializable {}
    @ConversationScoped public static class Conversation implements java.io.Serializable {}
    @Singleton public static class Single {}
    @Dependent public static class Local {}

    private static <T extends Annotation> void checkMapping(BeanManager manager, Class<?> beanType, T literal,
                                                            Class<T> scope, boolean normal, boolean passivating) {
        var annotation = observed(scope, manager.createAnnotatedType(beanType).getAnnotation(scope));
        var scopes = Map.of(literal, beanType);
        assertEquals(beanType, scopes.get(annotation));
        var bean = manager.resolve(manager.getBeans(scopes.get(annotation)));
        assertSame(literal.annotationType(), bean.getScope());
        assertEquals(normal, manager.isNormalScope(bean.getScope()));
        assertEquals(passivating, manager.isPassivatingScope(bean.getScope()));
    }

    @Test void runtimeScopeLiteralsResolveTheMatchingBeanAndItsPassivationRules() {
        try (var deployment = new CdiDeployment(new Extension() {}, Shared.class, Request.class, Session.class,
                Conversation.class, Single.class, Local.class)) {
            var manager = deployment.manager;
            checkMapping(manager, Shared.class, new ApplicationScoped.Literal(), ApplicationScoped.class, true, false);
            checkMapping(manager, Request.class, new RequestScoped.Literal(), RequestScoped.class, true, false);
            checkMapping(manager, Session.class, new SessionScoped.Literal(), SessionScoped.class, true, true);
            checkMapping(manager, Conversation.class, new ConversationScoped.Literal(), ConversationScoped.class, true, true);
            checkMapping(manager, Single.class, new SingletonLiteral(), Singleton.class, false, false);
            checkMapping(manager, Local.class, new Dependent.Literal(), Dependent.class, false, false);
            var single = manager.createInstance().select(Single.class, new Default.Literal());
            assertSame(single.get(), single.get());
        }
    }

    @Qualifier @Retention(RetentionPolicy.RUNTIME)
    public @interface Region {
        String value();
        @Nonbinding String note() default "";
    }
    private static class RegionKey extends AnnotationLiteral<Region> implements Region {
        final String value;
        RegionKey(String value) { super(); this.value = value; }
        public String value() { return value; }
        public String note() { return "caller"; }
    }

    @Region(value = "west", note = "service") @Dependent @Named("regional")
    public static class Service { public String text() { return "found"; } }

    @Test void cdiIgnoresNonbindingMembersWhileAnnotationEqualityIncludesThem() throws Exception {
        try (var deployment = new CdiDeployment(new Extension() {}, Service.class)) {
            var manager = deployment.manager;
            var requested = new RegionKey("west");
            AnnotationLiteral<Region> literal = requested;
            assertTrue(literal.toString().contains("west"));
            var declared = Service.class.getAnnotation(Region.class);
            assertNotEquals(requested, declared);
            assertTrue(manager.areQualifiersEquivalent(declared, requested));
            assertEquals(new Nonbinding.Literal(), observed(Nonbinding.class,
                    Region.class.getMethod("note").getAnnotation(Nonbinding.class)));
            assertEquals(new QualifierLiteral(), observed(Qualifier.class, Region.class.getAnnotation(Qualifier.class)));
            var name = NamedLiteral.of("regional");
            var bean = manager.resolve(manager.getBeans(name.value()));
            var any = observed(Any.class, bean.getQualifiers().stream().filter(Any.class::isInstance)
                    .findFirst().orElseThrow());
            var all = manager.createInstance().select(Service.class, any);
            assertTrue(all.select(new RegionKey("east")).isUnsatisfied());
            assertEquals("found", all.select(requested).get().text());
        }
    }

    public static class Base { public String id() { return "base"; } }
    public static class Replacement extends Base { public String id() { return "replacement"; } }
    @Vetoed public static class Ignored {}
    public static class Client { Base value; }
    public static class Mutate implements Extension {
        public void change(@Observes ProcessAnnotatedType<?> event) {
            Class<?> type = event.getAnnotatedType().getJavaClass();
            if (type == Replacement.class) event.configureAnnotatedType().add(new Specializes.Literal());
            if (type == Client.class) event.configureAnnotatedType().filterFields(f -> f.getJavaMember()
                    .getName().equals("value")).findFirst().orElseThrow().add(new InjectLiteral());
        }
    }

    @Test void specializationAndInjectedFieldsUseTheModifiedAnnotatedTypes() {
        try (var deployment = new CdiDeployment(new Mutate(), Base.class, Replacement.class, Client.class, Ignored.class)) {
            var instances = deployment.manager.createInstance();
            var excluded = observed(Vetoed.class, Ignored.class.getAnnotation(Vetoed.class));
            assertEquals(new Vetoed.Literal(), excluded);
            assertTrue(instances.select(Ignored.class).isUnsatisfied());
            assertEquals("replacement", instances.select(Client.class).get().value.id());
            assertEquals(Replacement.class, deployment.manager.resolve(deployment.manager.getBeans(Base.class)).getBeanClass());
        }
    }

    @Dependent public static class Lifecycle {
        static final ThreadLocal<List<String>> entries = ThreadLocal.withInitial(ArrayList::new);
        void onStart(@Observes Startup event) { entries.get().add("startup"); }
        void onStop(@Observes Shutdown event) { entries.get().add("shutdown"); }
    }

    @Test void explicitLifecycleEventsAreDeliveredInOrder() {
        try (var deployment = new CdiDeployment(new Extension() {}, Lifecycle.class)) {
            Lifecycle.entries.get().clear();
            var bus = deployment.manager.getEvent();
            bus.fire(new Startup());
            bus.fire(new Shutdown());
            assertEquals(List.of("startup", "shutdown"), Lifecycle.entries.get());
        } finally {
            Lifecycle.entries.remove();
        }
    }

    private static class Strings extends TypeLiteral<List<String>> { Strings() { super(); } }
    @Dependent public static class Lists {
        @Produces public List<String> names() { return List.of("Ada"); }
        @Produces public List<Integer> counts() { return List.of(2); }
    }

    @Test void genericLookupDistinguishesProducersWithTheSameRawType() {
        try (var deployment = new CdiDeployment(new Extension() {}, Lists.class)) {
            var instances = deployment.manager.createInstance();
            var names = new Strings();
            assertTrue(names.toString().contains("String"));
            assertTrue(instances.select(List.class).isUnsatisfied());
            assertTrue(instances.select(new TypeLiteral<List<?>>() {}).isAmbiguous());
            assertEquals(List.of("Ada"), instances.select(names).get());
            assertEquals(List.of(2), instances.select(new TypeLiteral<List<Integer>>() {}).get());
        }
    }

    @Dependent public static class Temporary {
        final List<String> history = new ArrayList<>();
        @jakarta.annotation.PostConstruct void start() { history.add("start"); }
        @jakarta.annotation.PreDestroy void release() { history.add("stop"); }
    }
    @Dependent public static class Consumer {
        Temporary seen;
        @Inject void setup(@TransientReference Temporary parameter) {
            seen = parameter;
            seen.history.add("setup");
        }
    }

    @Test void transientInitializerArgumentIsDestroyedBeforeTheConsumer() throws Exception {
        try (var deployment = new CdiDeployment(new Extension() {}, Temporary.class, Consumer.class)) {
            var parameter = Consumer.class.getDeclaredMethod("setup", Temporary.class).getParameters()[0];
            assertEquals(new TransientReference.Literal(), observed(TransientReference.class,
                    parameter.getAnnotation(TransientReference.class)));
            var instances = deployment.manager.createInstance().select(Consumer.class);
            var consumer = instances.get();
            observed(jakarta.annotation.PostConstruct.class, Temporary.class.getDeclaredMethod("start")
                    .getAnnotation(jakarta.annotation.PostConstruct.class));
            observed(jakarta.annotation.PreDestroy.class, Temporary.class.getDeclaredMethod("release")
                    .getAnnotation(jakarta.annotation.PreDestroy.class));
            assertEquals(List.of("start", "setup", "stop"), consumer.seen.history);
            instances.destroy(consumer);
            assertEquals(3, consumer.seen.history.size());
        }
    }
}
