// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.util.*;
import java.util.function.Supplier;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.*;
import jakarta.enterprise.inject.literal.*;
import jakarta.enterprise.inject.spi.*;
import jakarta.enterprise.inject.spi.configurator.*;
import jakarta.enterprise.util.TypeLiteral;
import jakarta.inject.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import static org.junit.jupiter.api.Assertions.*;

public class CdiPortableExtensionTest {
    @Stereotype @Retention(RetentionPolicy.RUNTIME)
    public @interface Local {}

    @Dependent public static class Key implements Supplier<String> {
        public String get() { return "key"; }
    }

    @Dependent public static class Ignored {}
    @Dependent public static class Removed {}
    @Dependent public static class Token {}

    public static class Select implements Extension {
        public void skip(@Observes ProcessAnnotatedType<Ignored> event) { event.veto(); }
        public void remove(@Observes ProcessBeanAttributes<Removed> event) { event.veto(); }

        public void customize(@Observes ProcessBeanAttributes<Key> event) {
            BeanAttributesConfigurator<Key> attrs = event.configureBeanAttributes();
            attrs.types(Set.of(Object.class));
            // GlassFish 8 Weld registers the type but returns null from this overload.
            attrs.addType(new TypeLiteral<Supplier<String>>() {});
            attrs.addType(Key.class).scope(Dependent.class).alternative(false)
                    .qualifiers(Set.of(Any.Literal.INSTANCE)).addQualifier(NamedLiteral.of("current"))
                    .addStereotype(Local.class).name("current");
        }
    }

    @Test void vetoAndAttributeChangesAffectResolution() {
        try (var deployment = new CdiDeployment(new Select(), Key.class, Ignored.class, Removed.class)) {
            var manager = deployment.manager;
            assertTrue(manager.getBeans(Ignored.class).isEmpty());
            assertTrue(manager.getBeans(Removed.class).isEmpty());
            var bean = manager.resolve(manager.getBeans("current"));
            assertEquals(Set.of(Local.class), bean.getStereotypes());
            assertEquals(Dependent.class, bean.getScope());
            assertFalse(bean.isAlternative());
            var keys = manager.createInstance().select(new TypeLiteral<Supplier<String>>() {}, NamedLiteral.of("current"));
            assertEquals("key", keys.get().get());
        }
    }

    @Deprecated public static class Target {
        final Key constructor;
        @Deprecated Key field;
        Key method;
        @Deprecated public Target(@Deprecated Key value) { constructor = value; }
        @Deprecated public void assign(Key value) { method = value; }
    }

    public static class InjectMembers implements Extension {
        private final boolean clear;
        InjectMembers(boolean clear) { this.clear = clear; }
        public void configure(@Observes ProcessAnnotatedType<Target> event) {
            var type = event.configureAnnotatedType();
            assertEquals(Target.class, type.getAnnotated().getJavaClass());
            var inject = InjectLiteral.INSTANCE;
            if (clear) type.removeAll();
            else type.remove(a -> a instanceof Deprecated);
            type.add(Dependent.Literal.INSTANCE);
            assertEquals(1, type.constructors().size());
            var ctor = type.filterConstructors(c -> c.getParameters().size() == 1).findFirst().orElseThrow();
            assertEquals(Target.class, ctor.getAnnotated().getJavaMember().getDeclaringClass());
            assertEquals(1, ctor.getAnnotated().getAnnotations(Deprecated.class).size());
            if (clear) ctor.removeAll();
            else ctor.remove(a -> a instanceof Deprecated);
            ctor.add(inject);
            assertEquals(1, ctor.params().size());
            var arg = ctor.filterParams(p -> p.getBaseType() == Key.class).findFirst().orElseThrow();
            assertEquals(0, arg.getAnnotated().getPosition());
            assertEquals(1, arg.getAnnotated().getAnnotations(Deprecated.class).size());
            assertEquals(Key.class, arg.getAnnotated().getJavaParameter().getType());
            arg.removeAll().add(Default.Literal.INSTANCE);

            assertEquals(3, type.fields().size());
            var field = type.filterFields(f -> f.getJavaMember().getName().equals("field")).findFirst().orElseThrow();
            assertEquals(Key.class, field.getAnnotated().getBaseType());
            assertEquals(1, field.getAnnotated().getAnnotations(Deprecated.class).size());
            field.remove(a -> a instanceof Deprecated).add(inject);

            assertFalse(type.methods().isEmpty());
            var method = type.filterMethods(m -> m.getJavaMember().getName().equals("assign"))
                    .findFirst().orElseThrow();
            assertEquals(void.class, method.getAnnotated().getBaseType());
            assertEquals(1, method.getAnnotated().getAnnotations(Deprecated.class).size());
            if (clear) method.removeAll();
            else method.remove(a -> a instanceof Deprecated);
            method.add(inject);
            assertEquals(1, method.params().size());
            method.filterParams(p -> p.getPosition() == 0).findFirst().orElseThrow()
                    .remove(a -> a instanceof Named).add(Default.Literal.INSTANCE);
        }
    }


    @ParameterizedTest @ValueSource(booleans = {true, false})
    void configurationAddsThreeIndependentDependentInjections(boolean clear) {
        try (var deployment = new CdiDeployment(new InjectMembers(clear), Key.class, Target.class)) {
            Target target = deployment.manager.createInstance().select(Target.class).get();
            assertEquals("key", target.constructor.get());
            assertEquals("key", target.field.get());
            assertEquals("key", target.method.get());
            assertEquals(3, Set.of(target.constructor, target.field, target.method).size());
        }
    }

    public static class Synthetic implements Extension {
        final List<String> events = new ArrayList<>();
        public void configure(@Observes AfterBeanDiscovery event, BeanManager manager) {
            var attrs = manager.createBeanAttributes(manager.createAnnotatedType(Key.class));
            event.<Key>addBean().read(attrs).beanClass(Key.class).id("supplier")
                    .types(Object.class).addType(new TypeLiteral<Supplier<String>>() {})
                    .addType(Key.class).name("supplied").scope(Dependent.class)
                    .qualifiers(Any.Literal.INSTANCE).addQualifier(NamedLiteral.of("supplied"))
                    .addStereotype(Local.class).alternative(false)
                    .createWith(ctx -> {
                        events.add("create");
                        return new Key();
                    }).destroyWith((key, ctx) -> events.add("destroy:" + key.get()));
            event.<Token>addBean().beanClass(Token.class).addTransitiveTypeClosure(Token.class)
                    .scope(Dependent.class).produceWith(instances -> {
                        events.add(instances.select(Key.class, NamedLiteral.of("supplied")).get().get());
                        return new Token();
                    }).disposeWith((token, instances) -> events.add("dispose"));
        }
    }

    @Test void disposingProductReleasesDependentCreations() {
        var extension = new Synthetic();
        try (var deployment = new CdiDeployment(extension, Ignored.class)) {
            var manager = deployment.manager;
            var bean = manager.resolve(manager.getBeans("supplied"));
            assertTrue(bean.getStereotypes().contains(Local.class));
            assertTrue(bean.getTypes().contains(new TypeLiteral<Supplier<String>>() {}.getType()));
            var instances = manager.createInstance().select(Token.class);
            var token = instances.get();
            assertEquals(List.of("create", "key"), extension.events);
            instances.destroy(token);
            assertEquals(List.of("create", "key", "dispose", "destroy:key"), extension.events);
        }
    }

    @Dependent public static class Registered { public String value() { return "live"; } }

    public static class Replaced implements Extension {
        public void label(@Observes ProcessAnnotatedType<Registered> event) {
            event.setAnnotatedType(new org.jboss.weld.util.annotated.AnnotatedTypeWrapper<>(
                    event.getAnnotatedType(), NamedLiteral.of("before")));
        }
        public void rename(@Observes ProcessBeanAttributes<Registered> event) {
            var original = event.getBeanAttributes();
            assertEquals("before", original.getName());
            event.setBeanAttributes(new org.jboss.weld.util.bean.ForwardingBeanAttributes<Registered>() {
                protected BeanAttributes<Registered> attributes() { return original; }
                @Override public String getName() { return "after"; }
            });
        }
    }

    @Test void replacementAttributesChangeElNameWhileRetainingTheOriginalQualifier() {
        try (var deployment = new CdiDeployment(new Replaced(), Registered.class)) {
            var manager = deployment.manager;
            assertTrue(manager.getBeans("before").isEmpty());
            assertEquals(1, manager.getBeans("after").size());
            var lookup = manager.createInstance().select(Registered.class, NamedLiteral.of("before"));
            assertEquals("live", lookup.get().value());
        }
    }

    public static class Explicit implements Extension {
        public void register(@Observes AfterBeanDiscovery event, BeanManager manager) {
            var type = manager.createAnnotatedType(Registered.class);
            var attrs = manager.createBeanAttributes(type);
            var bean = manager.createBean(attrs, Registered.class, manager.getInjectionTargetFactory(type));
            event.addBean(bean);
        }
    }

    @Test void explicitBeanRegistrationMakesANonDiscoveredClassAvailable() {
        try (var deployment = new CdiDeployment(new Explicit(), Key.class)) {
            var lookup = deployment.manager.createInstance().select(Registered.class);
            assertTrue(lookup.isResolvable());
            assertNotSame(lookup.get(), lookup.get());
            assertEquals("live", lookup.get().value());
        }
    }
}
