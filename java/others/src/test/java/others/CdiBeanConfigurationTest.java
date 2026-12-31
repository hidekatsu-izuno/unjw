// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.util.*;
import java.util.function.Supplier;
import java.util.stream.Collectors;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.*;
import jakarta.enterprise.inject.literal.NamedLiteral;
import jakarta.enterprise.inject.spi.*;
import jakarta.enterprise.inject.spi.configurator.*;
import jakarta.enterprise.util.TypeLiteral;
import jakarta.inject.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiBeanConfigurationTest {
    @Stereotype @Retention(RetentionPolicy.RUNTIME) public @interface Old {}
    @Stereotype @Retention(RetentionPolicy.RUNTIME) public @interface Active {}
    @Stereotype @Retention(RetentionPolicy.RUNTIME) public @interface Selected {}
    @Dependent public static class Input { String text = "sample"; }

    @Dependent public static class Template {
        @Inject Input first;
        @Inject Input second;
        @Inject Input third;
        @Inject Input fourth;
        @Inject Input discarded;
    }

    public interface Label { String label(); }
    public static class Product implements Label, Supplier<String> {
        private final String value;
        public Product(String value) { this.value = value; }
        public String get() { return value; }
        public String label() { return "label:" + value; }
    }

    private static final TypeLiteral<Supplier<String>> SUPPLIER = new TypeLiteral<>() {};

    public static class Register implements Extension {
        final Map<String, InjectionPoint> points = new HashMap<>();
        Extension source;
        final boolean sets;
        Register(boolean sets) { this.sets = sets; }

        public void collect(@Observes ProcessInjectionPoint<Template, Input> event) {
            var point = event.getInjectionPoint();
            points.put(point.getMember().getName(), point);
        }

        public void register(@Observes AfterBeanDiscovery event) {
            BeanConfigurator<Product> product = event.<Product>addBean().beanClass(Product.class)
                    .scope(Dependent.class).id("product").name("choice");
            product.types(Set.of(Object.class)).addTypes(Product.class, Label.class)
                    .addTypes(Set.of(SUPPLIER.getType()));
            product.qualifiers(Set.of(Any.Literal.INSTANCE))
                    .addQualifiers(Set.of(Default.Literal.INSTANCE)).addQualifiers(NamedLiteral.of("choice"));
            product.addStereotype(Old.class).stereotypes(Set.of(Active.class)).addStereotypes(Set.of(Selected.class));
            if (sets) {
                product.injectionPoints(points.get("discarded"));
                product.injectionPoints(Set.of(points.get("first")));
            } else {
                product.injectionPoints(Set.of(points.get("discarded")));
                product.injectionPoints(points.get("first"));
            }
            product.addInjectionPoint(points.get("second")).addInjectionPoints(points.get("third"))
                    .addInjectionPoints(Set.of(points.get("fourth")));
            product.produceWith(instances -> new Product(instances.select(Input.class).get().text));
        }

        public void track(@Observes ProcessSyntheticBean<Product> event) { source = event.getSource(); }
    }

    @Test void setAndVarargsReplacementBothDiscardEarlierInjectionPoints() {
        for (boolean sets : List.of(true, false)) {
            var extension = new Register(sets);
            try (var deployment = new CdiDeployment(extension, Input.class, Template.class)) {
                var manager = deployment.manager;
                Bean<?> bean = manager.resolve(manager.getBeans("choice"));
                assertSame(extension, extension.source);
                assertEquals(Set.of(Active.class, Selected.class), bean.getStereotypes());
                assertEquals(Set.of("first", "second", "third", "fourth"), bean.getInjectionPoints().stream()
                        .map(point -> point.getMember().getName()).collect(Collectors.toSet()));
                var lookup = manager.createInstance();
                assertEquals("sample", lookup.select(SUPPLIER, NamedLiteral.of("choice")).get().get());
                assertEquals("label:sample", lookup.select(Label.class).get().label());
            }
        }
    }

    @Dependent public static class DefaultProduct extends Product {
        public DefaultProduct() { super("original"); }
    }

    public static class Rewrite implements Extension {
        public void adjust(@Observes ProcessBeanAttributes<DefaultProduct> event) {
            event.ignoreFinalMethods();
            var config = event.configureBeanAttributes();
            config.types(Object.class).addTypes(Set.of(Product.class)).addTypes(Label.class);
            config.addTransitiveTypeClosure(DefaultProduct.class);
            config.qualifiers(Any.Literal.INSTANCE).addQualifiers(Default.Literal.INSTANCE)
                    .addQualifiers(Set.of(NamedLiteral.of("rewritten"))).name("rewritten");
            config.addStereotype(Old.class).stereotypes(Set.of(Active.class)).addStereotypes(Set.of(Selected.class));
        }
    }

    @Test void transitiveTypeClosureIncludesTheInheritedGenericSupplier() {
        try (var deployment = new CdiDeployment(new Rewrite(), DefaultProduct.class)) {
            var manager = deployment.manager;
            var bean = manager.resolve(manager.getBeans("rewritten"));
            assertEquals(Set.of(Active.class, Selected.class), bean.getStereotypes());
            assertEquals("original", manager.createInstance().select(SUPPLIER).get().get());
            assertEquals("label:original", manager.createInstance().select(Label.class,
                    NamedLiteral.of("rewritten")).get().label());
        }
    }
}
