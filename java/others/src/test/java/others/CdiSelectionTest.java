// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.lang.reflect.Modifier;
import java.util.*;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.inject.build.compatible.spi.*;
import jakarta.enterprise.inject.literal.NamedLiteral;
import jakarta.enterprise.lang.model.*;
import jakarta.enterprise.lang.model.declarations.*;
import jakarta.enterprise.lang.model.types.Type;
import jakarta.inject.Inject;
import org.jboss.weld.lite.extension.translator.LiteExtensionTranslator;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiSelectionTest {
    @Retention(RetentionPolicy.RUNTIME)
    @Repeatable(Labels.class)
    public @interface Label { String value(); }
    @Retention(RetentionPolicy.RUNTIME)
    public @interface Labels { Label[] value(); }

    public interface Endpoint { String describe(); }
    @Dependent public static class Prefix { String text() { return "ready"; } }
    @Dependent public static class Suffix { String text() { return "now"; } }

    @Dependent @Label("blue") @Label("fast")
    public static class Service implements Endpoint {
        @Label("input") Prefix prefix;
        @Label("input") private Prefix hidden;
        Suffix suffix;
        @Label("input") public void connect(Suffix value) { suffix = value; }
        @Label("input") public final void excluded(Suffix value) { throw new AssertionError(); }
        @Label("input") public void checked(Suffix value) throws Exception { throw new AssertionError(); }
        @Label("input") public static void shared(Suffix value) { throw new AssertionError(); }
        @Label("input") public <T extends CharSequence> void generic(T value) { throw new AssertionError(); }
        public String describe() { return prefix.text() + " " + suffix.text(); }
    }

    public static class SelectInputs implements BuildCompatibleExtension {
        private boolean accepts(DeclarationInfo item) {
            if (!item.isDeclaration() || item.isType()) return false;
            AnnotationTarget target = item.asDeclaration();
            if (!target.hasAnnotation(Label.class)) return false;
            if (item.isField()) {
                FieldInfo field = item.asField();
                assertSame(field, field.asField());
                assertEquals(DeclarationInfo.Kind.FIELD, field.kind());
                return !Modifier.isPrivate(field.modifiers()) && !field.isStatic() && !field.isFinal();
            }
            if (!item.isMethod()) return false;
            MethodInfo method = item.asMethod();
            assertSame(method, method.asMethod());
            assertEquals(DeclarationInfo.Kind.METHOD, method.kind());
            if (method.isAbstract() || method.isStatic() || method.isFinal()
                    || !method.throwsTypes().isEmpty() || !method.typeParameters().isEmpty()) return false;
            if (method.parameters().size() != 1) return false;
            var parameter = method.parameters().getFirst();
            assertEquals(DeclarationInfo.Kind.PARAMETER, parameter.kind());
            assertSame(parameter, parameter.asParameter());
            DeclarationInfo input = parameter;
            return input.isParameter() && input.asParameter().type().isClass()
                    && input.asParameter().type().asClass().declaration().name().equals(Suffix.class.getName());
        }

        @Enhancement(types = Service.class)
        public void configure(ClassConfig config) {
            DeclarationInfo declaration = config.info();
            if (!declaration.isClass()) return;
            ClassInfo bean = declaration.asClass();
            assertEquals(DeclarationInfo.Kind.CLASS, bean.kind());
            assertThrows(IllegalStateException.class, declaration::asType);
            if (!bean.isPlainClass() || !Modifier.isPublic(bean.modifiers()) || !bean.typeParameters().isEmpty()) return;
            if (bean.constructors().stream().noneMatch(c -> c.parameters().isEmpty())) return;
            if (bean.superInterfacesDeclarations().stream()
                    .noneMatch(i -> i.isInterface() && i.name().equals(Endpoint.class.getName()))) return;
            DeclarationInfo location = bean.packageInfo();
            if (!location.isPackage()) return;
            var pkg = location.asPackage();
            assertSame(pkg, pkg.asPackage());
            assertEquals(DeclarationInfo.Kind.PACKAGE, pkg.kind());
            var labels = new TreeSet<String>();
            AnnotationTarget annotated = bean;
            for (AnnotationInfo label : annotated.repeatableAnnotation(Label.class)) {
                labels.add(label.member("value").asString());
            }
            config.addAnnotation(NamedLiteral.of(location.asPackage().name() + "-" + String.join("-", labels)));
            for (var field : config.fields()) {
                if (accepts(field.info())) field.addAnnotation(Inject.class);
            }
            for (var method : config.methods()) {
                if (accepts(method.info())) method.addAnnotation(Inject.class);
            }
        }
    }

    @Test void selectorWiresOnlyEligibleFieldsAndInitializersAndNamesTheBean() {
        var extension = new LiteExtensionTranslator(Set.of(SelectInputs.class), getClass().getClassLoader());
        try (var deployment = new CdiDeployment(extension, Service.class, Prefix.class, Suffix.class)) {
            var manager = deployment.manager;
            assertEquals(1, manager.getBeans("others-blue-fast").size());
            var service = manager.createInstance().select(Service.class).get();
            assertEquals("ready now", service.describe());
            assertNull(service.hidden);
        }
    }

    @Dependent
    public static class Codecs implements Endpoint {
        public String describe() { return "codecs"; }
        @Label("format") public <T extends Number> T format(T value) { return value; }
        @Label("format") public <U extends CharSequence> U text(U value) { return value; }
        @Label("format") public static <T extends Number> T shared(T value) { return value; }
    }

    // Name a codec after the bound of its annotated numeric instance method.
    public static class Numeric implements BuildCompatibleExtension {
        @Enhancement(types = Codecs.class)
        public void name(ClassConfig config) {
            ClassInfo owner = config.info().asClass();
            if (owner.superInterfaces().stream().noneMatch(t -> t.isClass()
                    && t.asClass().declaration().name().equals(Endpoint.class.getName()))) return;
            for (MethodInfo candidate : owner.methods()) {
                DeclarationInfo declaration = candidate;
                if (declaration.kind() != DeclarationInfo.Kind.METHOD || candidate.receiverType() == null) continue;
                AnnotationTarget target = candidate;
                if (target.annotations().isEmpty()) continue;
                if (!target.hasAnnotation(a -> a.name().equals(Label.class.getName()))) continue;
                var names = target.annotations(a -> a.name().equals(Label.class.getName()));
                if (names.size() != 1 || candidate.parameters().size() != 1) continue;
                Type parameter = candidate.parameters().getFirst().type();
                if (!parameter.isTypeVariable()) continue;
                var variable = parameter.asTypeVariable();
                assertSame(variable, variable.asTypeVariable());
                assertEquals(Type.Kind.TYPE_VARIABLE, variable.kind());
                var bound = variable.bounds().getFirst();
                if (!bound.isClass() || !bound.asClass().declaration().name().equals(Number.class.getName())) continue;
                if (!candidate.returnType().asTypeVariable().name().equals(variable.name())) continue;
                String key = names.iterator().next().member("value").asString();
                config.addAnnotation(NamedLiteral.of(key + "-" + bound.asClass().declaration().simpleName()));
            }
        }
    }

    @Test void numericCodecIsRegisteredOnceAndPreservesInputType() {
        var extension = new LiteExtensionTranslator(Set.of(Numeric.class), getClass().getClassLoader());
        try (var deployment = new CdiDeployment(extension, Codecs.class)) {
            var manager = deployment.manager;
            assertTrue(manager.getBeans("format-CharSequence").isEmpty());
            var bean = manager.resolve(manager.getBeans("format-Number"));
            assertNotNull(bean);
            var context = manager.createCreationalContext(bean);
            try {
                var codecs = (Codecs) manager.getReference(bean, Codecs.class, context);
                assertEquals(37L, codecs.format(37L));
                assertEquals(1.75, codecs.format(1.75));
            } finally {
                context.release();
            }
        }
    }
}
