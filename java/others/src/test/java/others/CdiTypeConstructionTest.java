// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.inject.build.compatible.spi.*;
import jakarta.enterprise.lang.model.*;
import jakarta.enterprise.lang.model.types.*;
import jakarta.enterprise.lang.model.types.PrimitiveType.PrimitiveKind;
import jakarta.enterprise.inject.literal.NamedLiteral;
import org.jboss.weld.lite.extension.translator.LiteExtensionTranslator;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiTypeConstructionTest {
    @Dependent public static class Table {}

    public static class Build implements BuildCompatibleExtension {
        @Enhancement(types = Table.class)
        public void enhance(ClassConfig config, Types types) {
            var id = types.ofClass(config.info());
            assertEquals(Table.class.getName(), id.declaration().name());
            assertEquals(Type.Kind.CLASS, id.kind());
            assertSame(id, id.asClass());
            Type text = types.ofClass("java.lang.String");
            assertTrue(text.isClass());
            assertEquals(Type.Kind.CLASS, text.kind());
            assertSame(text, text.asType());
            AnnotationTarget target = text;
            assertTrue(target.isType());
            assertFalse(target.isDeclaration());
            assertSame(text, target.asType());
            assertThrows(IllegalStateException.class, target::asDeclaration);
            assertThrows(IllegalStateException.class, text::asDeclaration);

            var map = types.parameterized(Map.class, String.class, Table.class);
            var equivalent = types.parameterized(Map.class, text, id);
            var fromClass = types.parameterized(types.ofClass("java.util.Map"), text, id);
            for (var built : List.of(map, equivalent, fromClass)) {
                assertEquals(Type.Kind.PARAMETERIZED_TYPE, built.kind());
                assertSame(built, built.asParameterizedType());
                assertEquals("java.util.Map", built.declaration().name());
                assertEquals(List.of("java.lang.String", Table.class.getName()), built.typeArguments()
                        .stream().map(t -> t.asClass().declaration().name()).toList());
            }
            var matrix = types.ofArray(map, 2);
            assertEquals(Type.Kind.ARRAY, matrix.kind());
            assertSame(matrix, matrix.asArray());
            var element = matrix.componentType().asArray().componentType().asParameterizedType();
            assertEquals(2, element.typeArguments().size());
            assertEquals(Table.class.getName(), element.typeArguments().get(1).asClass().declaration().name());
            checkWildcards(types, text);
            checkPrimitives(types);
            config.addAnnotation(NamedLiteral.of(element.declaration().simpleName() + "Table"));
        }

        private void checkWildcards(Types types, Type text) {
            Type upper = types.wildcardWithUpperBound(text);
            assertTrue(upper.isWildcardType());
            var bound = upper.asWildcardType();
            assertSame(bound, bound.asWildcardType());
            assertEquals(Type.Kind.WILDCARD_TYPE, bound.kind());
            assertEquals("java.lang.String", bound.upperBound().asClass().declaration().name());
            assertNull(bound.lowerBound());
            var lower = types.wildcardWithLowerBound(text);
            assertEquals("java.lang.String", lower.lowerBound().asClass().declaration().name());
            assertNull(types.wildcardUnbounded().lowerBound());
        }

        private void checkPrimitives(Types types) {
            Type empty = types.ofVoid();
            assertTrue(empty.isVoid());
            assertSame(empty, empty.asVoid().asVoid());
            assertEquals("void", empty.asVoid().name());
            assertEquals(Type.Kind.VOID, empty.asVoid().kind());
            for (PrimitiveKind kind : PrimitiveKind.values()) {
                var value = types.ofPrimitive(kind);
                assertEquals(kind, value.primitiveKind());
                assertEquals(kind.name().toLowerCase(Locale.ROOT), value.name());
                assertEquals(Type.Kind.PRIMITIVE, value.kind());
                assertSame(value, value.asPrimitive());
                assertEquals(kind == PrimitiveKind.BOOLEAN, value.isBoolean());
                assertEquals(kind == PrimitiveKind.BYTE, value.isByte());
                assertEquals(kind == PrimitiveKind.SHORT, value.isShort());
                assertEquals(kind == PrimitiveKind.INT, value.isInt());
                assertEquals(kind == PrimitiveKind.LONG, value.isLong());
                assertEquals(kind == PrimitiveKind.FLOAT, value.isFloat());
                assertEquals(kind == PrimitiveKind.DOUBLE, value.isDouble());
                assertEquals(kind == PrimitiveKind.CHAR, value.isChar());
            }
        }
    }

    @Test void createNestedGenericArrayAndResolveBeanByDerivedName() {
        var extension = new LiteExtensionTranslator(Set.of(Build.class), getClass().getClassLoader());
        try (var deployment = new CdiDeployment(extension, Table.class)) {
            assertEquals(Table.class, deployment.manager.resolve(deployment.manager.getBeans("MapTable")).getBeanClass());
        }
    }
}
