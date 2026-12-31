// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.util.*;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.inject.build.compatible.spi.*;
import jakarta.enterprise.lang.model.*;
import jakarta.enterprise.lang.model.declarations.*;
import jakarta.enterprise.lang.model.types.Type;
import jakarta.inject.Qualifier;
import org.jboss.weld.lite.extension.translator.LiteExtensionTranslator;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiRoutingTest {
    public enum Zone { EAST, WEST }
    @Qualifier @Retention(RetentionPolicy.RUNTIME)
    public @interface Route {
        Zone value();
        Class<?> payload();
    }
    @Retention(RetentionPolicy.RUNTIME)
    public @interface Routes {
        Zone[] value();
        Zone[] fallback();
    }
    @Retention(RetentionPolicy.RUNTIME)
    public @interface Items {
        Class<?>[] value();
        Class<?>[] copies();
    }
    @Retention(RetentionPolicy.RUNTIME)
    public @interface Destination {
        Class<?> value();
        Zone where();
    }
    public record Packet(String body, int count) {}
    @Dependent public static class Handler {
        public String handle(Packet packet) { return packet.body().repeat(packet.count()); }
    }
    @Route(value = Zone.WEST, payload = Packet.class) static class West {}
    @Route(value = Zone.EAST, payload = Packet.class) static class East {}

    public static class Register implements BuildCompatibleExtension {
        @Enhancement(types = Handler.class)
        public void assign(ClassConfig config, Types types) {
            var packet = types.of(Packet.class).asClass().declaration();
            assertTrue(packet.isRecord());
            assertTrue(packet.isFinal());
            assertFalse(packet.isEnum());
            assertEquals(Record.class.getName(), packet.superClassDeclaration().name());
            assertEquals(Record.class.getName(), packet.superClass().asClass().declaration().name());
            var fields = new HashMap<String, Type.Kind>();
            for (RecordComponentInfo component : packet.recordComponents()) {
                DeclarationInfo item = component;
                assertTrue(item.isRecordComponent());
                assertEquals(DeclarationInfo.Kind.RECORD_COMPONENT, component.kind());
                assertSame(component, item.asRecordComponent());
                assertSame(component, component.asRecordComponent());
                assertEquals(packet.name(), component.declaringRecord().name());
                assertEquals(component.name(), component.accessor().name());
                assertEquals(component.name(), component.field().name());
                assertEquals(component.type().kind(), component.field().type().kind());
                assertEquals(component.type().kind(), component.accessor().returnType().kind());
                fields.put(component.name(), component.type().kind());
            }
            assertEquals(Map.of("body", Type.Kind.CLASS, "count", Type.Kind.PRIMITIVE), fields);
            var zone = types.of(Zone.class).asClass().declaration();
            assertTrue(zone.isEnum());
            var services = ServiceLoader.load(BuildServices.class).stream().map(ServiceLoader.Provider::get)
                    .sorted(Comparator.comparingInt(jakarta.enterprise.inject.spi.Prioritized::getPriority)).toList();
            var service = services.getFirst();
            var prioritized = InvocationEvidence.observed(jakarta.enterprise.inject.spi.Prioritized.class, service);
            assertTrue(services.stream().allMatch(candidate -> candidate.getPriority() >= prioritized.getPriority()));
            var factory = service.annotationBuilderFactory();
            var route = types.of(Route.class).asClass().declaration();
            assertTrue(route.isAnnotation());
            var west = factory.create(Destination.class).value(packet).member("where", Zone.class, "WEST").build();
            var east = factory.create(Destination.class).value(types.of(Packet.class))
                    .member("where", zone, "EAST").build();
            assertEquals(Zone.WEST, west.member("where").asEnum(Zone.class));
            assertEquals(Zone.EAST, east.member("where").asEnum(Zone.class));
            assertEquals(packet.name(), west.value().asType().asClass().declaration().name());
            assertEquals(packet.name(), east.value().asType().asClass().declaration().name());
            var selected = factory.create(route).value(zone, "WEST").member("payload", packet).build();
            assertEquals(Zone.class.getName(), selected.value().asEnumClass().name());
            assertEquals("WEST", selected.value().asEnumConstant());
            assertEquals(packet.name(), selected.member("payload").asType().asClass().declaration().name());
            // Creating another resolver must leave the active discovery service available.
            new BuildServicesResolver();
            var copied = AnnotationBuilder.of(Route.class).member("value", selected.value())
                    .member("payload", types.of(Packet.class)).build();
            assertEquals(Zone.WEST, copied.value().asEnum(Zone.class));
            assertEquals(Route.class.getName(), copied.declaration().name());
            assertFalse(copied.isRepeatable());
            checkArrays(factory, packet, types.of(Packet.class));
            config.addAnnotation(copied);
        }

        private void checkArrays(AnnotationBuilderFactory factory, ClassInfo packet, Type type) {
            Zone[] pair = {Zone.WEST, Zone.EAST};
            var routes = factory.create(Routes.class).value(pair).member("fallback", pair).build();
            for (var member : routes.members().values()) {
                assertEquals(List.of("WEST", "EAST"), member.asArray().stream()
                        .map(AnnotationMember::asEnumConstant).toList());
            }
            for (var info : List.of(
                    factory.create(Items.class).value(new ClassInfo[]{packet}).member("copies", new Type[]{type}).build(),
                    factory.create(Items.class).value(new Type[]{type}).member("copies", new ClassInfo[]{packet}).build())) {
                for (var member : info.members().values()) {
                    assertEquals(packet.name(), member.asArray().getFirst().asType().asClass().declaration().name());
                }
            }
        }
    }

    @Test void qualifierBuiltFromRecordAndEnumSelectsOnlyMatchingHandler() {
        var extension = new LiteExtensionTranslator(Set.of(Register.class), getClass().getClassLoader());
        try (var deployment = new CdiDeployment(extension, Handler.class)) {
            var handlers = deployment.manager.createInstance().select(Handler.class);
            assertTrue(handlers.select(East.class.getAnnotation(Route.class)).isUnsatisfied());
            Handler west = handlers.select(West.class.getAnnotation(Route.class)).get();
            assertEquals("gogo", west.handle(new Packet("go", 2)));
        }
    }

    public static class EnumArrayRegression implements BuildCompatibleExtension {
        @Enhancement(types = Handler.class)
        public void reproduce(ClassConfig config, Types types) {
            var zone = types.of(Zone.class).asClass().declaration();
            String[] pair = {"WEST", "EAST"};
            // GlassFish 8 Weld constructs Enum[] for both name-based overloads.
            for (var info : List.of(
                    AnnotationBuilder.of(Routes.class).value(zone, pair).member("fallback", Zone.class, pair).build(),
                    AnnotationBuilder.of(Routes.class).value(Zone.class, pair).member("fallback", zone, pair).build())) {
                for (var name : List.of("value", "fallback")) {
                    var failure = assertThrows(jakarta.enterprise.inject.spi.DefinitionException.class,
                            () -> info.member(name));
                    var invocation = assertInstanceOf(java.lang.reflect.InvocationTargetException.class, failure.getCause());
                    var cast = assertInstanceOf(ClassCastException.class, invocation.getCause());
                    assertTrue(cast.getMessage().contains(Zone[].class.getName()));
                }
            }
            config.addAnnotation(jakarta.enterprise.inject.literal.NamedLiteral.of("reproduced"));
        }
    }

    @Test void weldLosesEnumComponentTypeWhenBuildingArraysFromNames() {
        var extension = new LiteExtensionTranslator(Set.of(EnumArrayRegression.class), getClass().getClassLoader());
        try (var deployment = new CdiDeployment(extension, Handler.class)) {
            assertEquals(1, deployment.manager.getBeans("reproduced").size());
        }
    }
}
