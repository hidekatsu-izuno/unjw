// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.classfile.*;
import java.lang.classfile.attribute.*;
import java.lang.classfile.instruction.*;
import java.lang.constant.*;
import java.lang.invoke.MethodHandles;
import java.util.*;
import java.util.concurrent.atomic.AtomicInteger;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ClassfileTransformTest {
    static class Sample {
        @Deprecated static final int FIRST = 12;
        @Deprecated static final int SECOND = 13;
        @Deprecated static int total() { return 127; }
        static String label(int n) { return "count=" + n; }
    }

    private final ClassFile format = ClassFile.of();

    private ClassModel sample() throws Exception {
        try (var input = Sample.class.getResourceAsStream("ClassfileTransformTest$Sample.class")) {
            return format.parse(input.readAllBytes());
        }
    }

    @Test void chainedTransformsRemoveOnlySelectedAttributesAndRunPerMember() throws Exception {
        var original = sample();
        var fieldEnds = new AtomicInteger();
        var methodEnds = new AtomicInteger();
        var codeEnds = new AtomicInteger();
        var fields = FieldTransform.ofStateful(() ->
                FieldTransform.dropping(element -> element instanceof DeprecatedAttribute)
                        .andThen(FieldTransform.endHandler(builder -> fieldEnds.incrementAndGet())));
        var methods = MethodTransform.ofStateful(() ->
                MethodTransform.dropping(element -> element instanceof DeprecatedAttribute)
                        .andThen(MethodTransform.endHandler(builder -> methodEnds.incrementAndGet())));
        var bodies = CodeTransform.ofStateful(() -> CodeTransform.endHandler(builder -> codeEnds.incrementAndGet()));
        var transform = ClassTransform.transformingFields(fields)
                .andThen(ClassTransform.transformingMethods(methods))
                .andThen(ClassTransform.transformingMethodBodies(bodies));
        byte[] bytes = format.transformClass(original, transform);
        assertTrue(format.verify(bytes).isEmpty());
        var copy = format.parse(bytes);
        assertEquals(2, fieldEnds.get());
        assertEquals(original.methods().size(), methodEnds.get());
        assertEquals(methodEnds.get(), codeEnds.get());
        assertTrue(original.fields().getFirst().findAttribute(Attributes.deprecated()).isPresent());
        for (var field : copy.fields()) {
            assertTrue(field.findAttribute(Attributes.deprecated()).isEmpty());
            assertTrue(field.findAttribute(Attributes.runtimeVisibleAnnotations()).isPresent());
        }
        assertTrue(copy.methods().stream().noneMatch(m -> m.findAttribute(Attributes.deprecated()).isPresent()));
        assertEquals(original.methods().size(), copy.methods().size());
    }

    @Test void integerConstantRewriteChangesOnlyTheReturnedValue() throws Throwable {
        var original = sample();
        var changed = new AtomicInteger();
        CodeTransform constants = (builder, element) -> {
            if (element instanceof ConstantInstruction.ArgumentConstantInstruction literal
                    && literal.constantValue().equals(127)) {
                assertEquals(TypeKind.INT, literal.typeKind());
                ConstantInstruction instruction = literal;
                assertEquals(TypeKind.INT, instruction.typeKind());
                builder.loadConstant(321);
                changed.incrementAndGet();
            } else if (element instanceof InvokeDynamicInstruction concat) {
                assertEquals("(I)Ljava/lang/String;", concat.type().stringValue());
                assertEquals("makeConcatWithConstants", concat.bootstrapMethod().methodName());
                assertTrue(concat.bootstrapArgs().getFirst().toString().contains("count="));
                builder.invokedynamic(concat.invokedynamic());
            } else {
                builder.with(element);
            }
        };
        MethodTransform rewrite = (method, element) -> {
            if (element instanceof CodeModel code) method.transformCode(code, constants);
            else method.with(element);
        };
        byte[] bytes = format.transformClass(original, ClassTransform.transformingMethods(rewrite));
        assertEquals(1, changed.get());
        assertTrue(format.verify(bytes).isEmpty());
        var lookup = MethodHandles.lookup().defineHiddenClass(bytes, true);
        var result = lookup.lookupClass();
        assertEquals(127, Sample.total());
        assertEquals(321, result.getDeclaredMethod("total").invoke(null));
        assertEquals("count=4", result.getDeclaredMethod("label", int.class).invoke(null, 4));
    }

    @Test void hierarchyCachePreventsRepeatedResourceReads() {
        var loader = getClass().getClassLoader();
        var reads = new AtomicInteger();
        var resolver = ClassHierarchyResolver.ofResourceParsing(desc -> {
            reads.incrementAndGet();
            return loader.getResourceAsStream("java/util/ArrayList.class");
        }).cached(HashMap::new);
        var list = ClassDesc.of("java.util.ArrayList");
        var first = resolver.getClassInfo(list);
        assertNotNull(first);
        assertSame(first, resolver.getClassInfo(list));
        assertEquals(1, reads.get());
        for (var other : List.of(ClassHierarchyResolver.ofClassLoading(loader),
                ClassHierarchyResolver.ofClassLoading(MethodHandles.lookup()),
                ClassHierarchyResolver.ofResourceParsing(loader))) {
            assertEquals(first, other.getClassInfo(list));
            assertNull(other.getClassInfo(ClassDesc.of("others.NoSuchClass")));
        }
    }
}
