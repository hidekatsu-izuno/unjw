// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.inject.build.compatible.spi.*;
import jakarta.enterprise.inject.literal.NamedLiteral;
import jakarta.enterprise.lang.model.*;
import jakarta.inject.*;
import org.jboss.weld.lite.extension.translator.LiteExtensionTranslator;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiInjectionTest {
    public interface Channel { String address(); }

    @Dependent @Named("left")
    public static class Left implements Channel {
        public String address() { return "A"; }
    }

    @Dependent @Named("right")
    public static class Right implements Channel {
        public String address() { return "B"; }
    }

    @Dependent @Named("before")
    public static class Router {
        @Named("left") Channel first;
        Channel second, third, fourth;
        @Inject public void pair(Channel a, Channel b) {
            third = a;
            fourth = b;
        }
        @Deprecated public void connect(@Named("right") Channel destination) {
            second = destination;
        }
        String route() { return first.address() + second.address(); }
    }

    public static class Wire implements BuildCompatibleExtension {
        @Enhancement(types = Router.class)
        public void enhance(ClassConfig config, Types types) {
            AnnotationInfo inject = types.of(Template.class).asClass().declaration()
                    .fields().stream().filter(f -> f.name().equals("channel")).findFirst().orElseThrow()
                    .annotation(Inject.class);
            AnnotationInfo left = types.of(Left.class).asClass().declaration().annotation(Named.class);
            AnnotationInfo scope = config.info().annotation(Dependent.class);
            assertTrue(config.constructors().stream().anyMatch(c -> c.info().parameters().isEmpty()));
            config.removeAnnotation(a -> a.name().equals(Named.class.getName()))
                    .removeAllAnnotations().addAnnotation(scope).addAnnotation(NamedLiteral.of("router"));

            FieldConfig field = config.fields().stream().filter(f -> f.info().name().equals("first"))
                    .findFirst().orElseThrow();
            field.removeAnnotation(a -> a.name().equals(Named.class.getName()))
                    .removeAllAnnotations().addAnnotation(inject).addAnnotation(NamedLiteral.of("right"));

            MethodConfig method = config.methods().stream().filter(m -> m.info().name().equals("connect"))
                    .findFirst().orElseThrow();
            method.removeAnnotation(a -> a.name().equals(Deprecated.class.getName()))
                    .removeAllAnnotations().addAnnotation(inject).addAnnotation(Template.class.getAnnotation(Deprecated.class));
            ParameterConfig parameter = method.parameters().getFirst();
            parameter.removeAnnotation(a -> a.name().equals(Named.class.getName())).removeAllAnnotations()
                    .addAnnotation(NamedLiteral.of("right"));
            DeclarationConfig selected = parameter;
            assertTrue(selected.info().isParameter());
            selected.removeAnnotation(a -> a.name().equals(Named.class.getName())).addAnnotation(left);

            var pair = config.methods().stream().filter(m -> m.info().name().equals("pair"))
                    .findFirst().orElseThrow().parameters();
            pair.getFirst().addAnnotation(left);
            DeclarationConfig last = pair.getLast();
            last.addAnnotation(NamedLiteral.of("right"));
        }
    }

    @Deprecated
    static class Template { @Inject Channel channel; }

    @Test void extensionRewiresFieldAndInitializerBeforeInstantiation() {
        var extension = new LiteExtensionTranslator(Set.of(Wire.class), getClass().getClassLoader());
        try (var deployment = new CdiDeployment(extension, Left.class, Right.class, Router.class)) {
            var manager = deployment.manager;
            assertTrue(manager.getBeans("before").isEmpty());
            var beans = manager.getBeans("router");
            assertEquals(1, beans.size());
            var bean = manager.resolve(beans);
            assertEquals(4, bean.getInjectionPoints().size());
            var field = bean.getInjectionPoints().stream().filter(point -> point.getMember().getName().equals("first"))
                    .findFirst().orElseThrow();
            var added = InvocationEvidence.observed(Inject.class, field.getAnnotated().getAnnotation(Inject.class));
            assertFalse(((java.lang.reflect.Field) field.getMember()).isAnnotationPresent(added.annotationType()));
            var scope = InvocationEvidence.observed(Dependent.class,
                    manager.createAnnotatedType(Router.class).getAnnotation(Dependent.class));
            assertSame(scope.annotationType(), bean.getScope());
            var instance = manager.createInstance().select(Router.class, NamedLiteral.of("router"));
            var first = instance.get();
            assertEquals("BA", first.route());
            assertEquals("A", first.third.address());
            assertEquals("B", first.fourth.address());
            assertNotSame(first, instance.get());
        }
    }
}
