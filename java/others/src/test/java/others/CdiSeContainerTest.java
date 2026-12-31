// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import jakarta.decorator.Delegate;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.*;
import jakarta.enterprise.inject.se.*;
import jakarta.enterprise.inject.spi.*;
import jakarta.enterprise.inject.spi.Extension;
import org.junit.jupiter.api.Test;
import others.se.Service;
import others.se.sub.Extra;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;

public class CdiSeContainerTest {
    public static class Probe implements Extension {
        final List<String> stages = new ArrayList<>();
        BeforeShutdown last;
        void start(@Observes AfterDeploymentValidation event) { stages.add("ready"); }
        void stop(@Observes BeforeShutdown event) { stages.add("closed"); last = event; }
    }

    public static class Ignore implements Extension {
        final Set<Class<?>> matched = new HashSet<>();
        void veto(@Observes @WithAnnotations(jakarta.enterprise.context.Dependent.class) ProcessAnnotatedType<?> type) {
            var javaClass = type.getAnnotatedType().getJavaClass();
            matched.add(javaClass);
            if (javaClass == Extra.class) type.veto();
        }
    }

    private static SeContainerInitializer setup() {
        return SeContainerInitializer.newInstance().disableDiscovery()
                .setClassLoader(CdiSeContainerTest.class.getClassLoader())
                .setProperties(Map.of("org.jboss.weld.bootstrap.concurrentDeployment", false))
                .addProperty("org.jboss.weld.se.archive.isolation", false);
    }

    @Test void configuredAlternativesDecoratorsAndInterceptorsParticipateInResolution() throws Exception {
        var probe = new Probe();
        SeContainer container = setup().addPackages(true, Service.class)
                .addExtensions(probe).selectAlternatives(Service.Preferred.class)
                .enableDecorators(Service.Brackets.class).enableInterceptors(Service.Log.class).initialize();
        try {
            assertTrue(container.isRunning());
            assertEquals(List.of("ready"), probe.stages);
            var manager = container.getBeanManager();
            var beans = container.getBeanContainer();
            var selected = beans.resolve(beans.getBeans(Service.class));
            assertEquals(Service.Preferred.class, selected.getBeanClass());
            assertTrue(selected.isAlternative());
            var alternative = observed(Alternative.class, selected.getBeanClass().getAnnotation(Alternative.class));
            assertEquals(new Alternative.Literal(), alternative);
            assertEquals(42, container.select(Extra.class).get().score());
            assertEquals("logged:Reader:Preferred[preferred]", container.select(Service.Reader.class).get().value());
            observed(Intercepted.class, Service.Log.class.getDeclaredField("intercepted").getAnnotation(Intercepted.class));
            observed(Decorated.class, Service.Brackets.class.getDeclaredField("decorated").getAnnotation(Decorated.class));
            var decorator = manager.resolveDecorators(Set.of(Service.class)).getFirst();
            assertEquals(Service.Brackets.class, decorator.getBeanClass());
            observed(jakarta.decorator.Decorator.class,
                    decorator.getBeanClass().getAnnotation(jakarta.decorator.Decorator.class));
            var field = decorator.getBeanClass().getDeclaredField("next");
            observed(Delegate.class, field.getAnnotation(Delegate.class));
            assertEquals(field.getGenericType(), decorator.getDelegateType());
        } finally {
            container.close();
        }
        assertFalse(container.isRunning());
        assertEquals(List.of("ready", "closed"), probe.stages);
        observed(BeforeShutdown.class, probe.last);
    }

    @Test void alternativeStereotypeAndExplicitExtensionChangeDiscovery() throws Exception {
        try (SeContainer container = setup().addPackages(true, Service.class.getPackage()).addExtensions(Ignore.class)
                .selectAlternativeStereotypes(Service.Special.class).initialize()) {
            assertTrue(container.select(Extra.class).isUnsatisfied());
            assertEquals("special", container.select(Service.class).get().read());
            var manager = container.getBeanManager();
            var bean = manager.resolve(manager.getBeans(Service.class));
            assertTrue(bean.getStereotypes().contains(Service.Special.class));
            observed(Stereotype.class, Service.Special.class.getAnnotation(Stereotype.class));
            var extension = manager.getExtension(Ignore.class);
            observed(Extension.class, extension);
            var parameter = Ignore.class.getDeclaredMethod("veto", ProcessAnnotatedType.class).getParameters()[0];
            var filter = observed(WithAnnotations.class, parameter.getAnnotation(WithAnnotations.class));
            assertArrayEquals(new Class<?>[]{jakarta.enterprise.context.Dependent.class}, filter.value());
            assertTrue(extension.matched.contains(Extra.class));
            assertFalse(extension.matched.contains(Service.Log.class));
        }
    }

    @jakarta.enterprise.context.Dependent
    public static class Increment {
        public int step() { return 1; }
    }

    @Specializes @jakarta.enterprise.context.Dependent
    public static class EvenIncrement extends Increment {
        @Override public int step() { return 2; }
    }

    @Model
    public static class Counter {
        @jakarta.inject.Inject Increment increment;
        private int value;
        public int next() { return value += increment.step(); }
    }

    @jakarta.enterprise.context.Dependent
    public static class Requests {
        @jakarta.inject.Inject Counter counter;

        @jakarta.enterprise.context.control.ActivateRequestContext
        public List<Integer> invoke() { return List.of(counter.next(), counter.next()); }

        public int outside() { return counter.next(); }
    }

    @Test void specializedModelIsSharedWithinOneRequestAndReleasedAfterReturn() throws Exception {
        try (var deployment = new CdiDeployment(new Probe(), Counter.class, Increment.class, EvenIncrement.class, Requests.class)) {
            var manager = deployment.manager;
            var selected = manager.resolve(manager.getBeans(Increment.class));
            assertEquals(EvenIncrement.class, selected.getBeanClass());
            assertEquals(Counter.class, manager.resolve(manager.getBeans("counter")).getBeanClass());
            observed(Model.class, Counter.class.getAnnotation(Model.class));
            observed(Specializes.class, selected.getBeanClass().getAnnotation(Specializes.class));
            var operation = Requests.class.getMethod("invoke");
            var activate = jakarta.enterprise.context.control.ActivateRequestContext.class;
            observed(activate, operation.getAnnotation(activate));
            var requests = manager.createInstance().select(Requests.class).get();
            assertThrows(jakarta.enterprise.context.ContextNotActiveException.class, requests::outside);
            assertEquals(List.of(2, 4), requests.invoke());
            assertEquals(List.of(2, 4), requests.invoke());
            assertThrows(jakarta.enterprise.context.ContextNotActiveException.class, requests::outside);
        }
    }

    @Test void nonRecursivePackageDiscoveryLeavesSubpackagesOut() {
        for (boolean useClass : List.of(true, false)) {
            var init = setup();
            if (useClass) init.addPackages(Service.class);
            else init.addPackages(Service.class.getPackage());
            try (var container = init.initialize()) {
                assertTrue(container.select(Extra.class).isUnsatisfied());
                assertEquals("standard", container.select(Service.class).get().read());
                assertEquals("standard", container.select(Service.Reader.class).get().value());
            }
        }
    }

    public static class Guest {
        @jakarta.inject.Inject Service service;
        final List<String> events = new ArrayList<>();
        @jakarta.annotation.PostConstruct void ready() { events.add(service.read()); }
        @jakarta.annotation.PreDestroy void close() { events.add("closed"); }
    }

    @Test void unmanagedObjectReceivesInjectionBeforeLifecycleCallbacks() {
        try (var container = setup().addPackages(Service.class).initialize()) {
            assertTrue(container.select(Guest.class).isUnsatisfied());
            var unmanaged = new Unmanaged<>(Guest.class);
            var instance = unmanaged.newInstance().produce().inject().postConstruct();
            Guest guest = instance.get();
            try {
                assertNotNull(guest.service);
                assertEquals(List.of("standard"), guest.events);
                var beans = container.getBeanManager().getBeans(Service.class);
                var qualifier = beans.iterator().next().getQualifiers().stream()
                        .filter(Default.class::isInstance).findFirst().orElseThrow();
                var standard = observed(Default.class, qualifier);
                assertEquals("standard", container.select(Service.class, standard).get().read());
            } finally {
                instance.preDestroy().dispose();
            }
            assertEquals(List.of("standard", "closed"), guest.events);
        }
    }
}
