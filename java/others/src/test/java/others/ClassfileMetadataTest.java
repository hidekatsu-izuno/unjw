// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.classfile.*;
import java.lang.classfile.attribute.*;
import java.lang.classfile.constantpool.*;
import java.lang.constant.*;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;

class ClassfileMetadataTest {
    @Retention(RetentionPolicy.RUNTIME) @interface Visible {}
    @Retention(RetentionPolicy.CLASS) @interface Hidden {}
    @Retention(RetentionPolicy.RUNTIME)
    @java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE_USE)
    @interface Tagged {}
    static @Tagged String label;
    static @Tagged String text() { return label; }

    static void accept(@Visible String first, @Hidden int second) {}

    @Test void annotationTablesKeepEmptyParameterSlots() throws Exception {
        try (var input = getClass().getResourceAsStream("ClassfileMetadataTest.class")) {
            var model = ClassFile.of().parse(input.readAllBytes());
            var method = model.methods().stream().filter(m -> m.methodName().equalsString("accept"))
                    .findFirst().orElseThrow();
            var visible = method.findAttribute(Attributes.runtimeVisibleParameterAnnotations()).orElseThrow();
            var hidden = method.findAttribute(Attributes.runtimeInvisibleParameterAnnotations()).orElseThrow();
            assertEquals(2, visible.parameterAnnotations().size());
            assertEquals(2, hidden.parameterAnnotations().size());
            assertTrue(visible.parameterAnnotations().getLast().isEmpty());
            assertTrue(hidden.parameterAnnotations().getFirst().isEmpty());
            assertEquals(Visible.class.descriptorString(),
                    visible.parameterAnnotations().getFirst().getFirst().className().stringValue());
            assertEquals(Hidden.class.descriptorString(),
                    hidden.parameterAnnotations().getLast().getFirst().className().stringValue());
        }
    }

    @Test void moduleMainClassAndDebugBytesSurviveRoundTrip() {
        var main = ClassDesc.of("example.Main");
        var module = ModuleAttribute.of(ModuleDesc.of("example"), b -> {});
        byte[] debug = {0, 42, -1};
        var format = ClassFile.of();
        var bytes = format.buildModule(module, b -> b.with(ModuleMainClassAttribute.of(main))
                .with(SourceDebugExtensionAttribute.of(debug)));
        var model = format.parse(bytes);
        assertEquals(main, model.findAttribute(Attributes.moduleMainClass()).orElseThrow().mainClass().asSymbol());
        assertArrayEquals(debug, model.findAttribute(Attributes.sourceDebugExtension()).orElseThrow().contents());
    }

    static final class Revision extends CustomAttribute<Revision> {
        final int value;
        final Utf8Entry name;
        Revision(AttributeMapper<Revision> mapper, int value, Utf8Entry name) {
            super(mapper);
            this.value = value;
            this.name = name;
        }
        public Utf8Entry attributeName() { return name == null ? super.attributeName() : name; }
    }

    static class RevisionMapper implements AttributeMapper<Revision> {
        public String name() { return "Revision"; }
        public AttributeStability stability() { return AttributeStability.STATELESS; }
        public Revision readAttribute(AttributedElement enclosing, ClassReader reader, int pos) {
            if (reader.readInt(pos - 4) != 4) throw new IllegalArgumentException("revision length");
            return new Revision(this, reader.readInt(pos), reader.readEntry(pos - 6, Utf8Entry.class));
        }
        public void writeAttribute(BufWriter out, Revision revision) {
            out.writeIndex(revision.attributeName());
            out.writeInt(4);
            out.writeInt(revision.value);
        }
    }

    @Test void customAttributeUsesTheConfiguredMapperForBothDirections() {
        var calls = new ArrayList<String>();
        AttributeMapper<Revision> codec = new RevisionMapper();
        var tracing = new RevisionMapper() {
            public Revision readAttribute(AttributedElement enclosing, ClassReader reader, int pos) {
                calls.add("read");
                var decoded = codec.readAttribute(enclosing, reader, pos);
                return new Revision(this, decoded.value, decoded.attributeName());
            }
            public void writeAttribute(BufWriter out, Revision revision) {
                calls.add("write");
                codec.writeAttribute(out, revision);
            }
        };
        var option = ClassFile.AttributeMapperOption.of(key -> key.equalsString(tracing.name()) ? tracing : null);
        var format = ClassFile.of(observed(ClassFile.Option.class, option));
        var bytes = format.build(ClassDesc.of("example.Data"), b -> b.with(new Revision(tracing, 0x10304050, null)));
        var revision = format.parse(bytes).findAttribute(tracing).orElseThrow();
        assertEquals(0x10304050, revision.value);
        assertEquals("CustomAttribute[name=Revision]", revision.toString());
        assertEquals(List.of("write", "read"), calls);
    }

    @Test void transformationEnclosesEveryCopiedElementBetweenStartAndEnd() {
        var format = ClassFile.of();
        var name = ClassDesc.of("example.Copy");
        var model = format.parse(format.build(name, b -> b.withField("id", ConstantDescs.CD_int, 0)
                .withMethodBody("run", MethodTypeDesc.of(ConstantDescs.CD_void), ClassFile.ACC_STATIC,
                        code -> code.return_())));
        var events = new ArrayList<String>();
        ClassFileTransform<?, ClassElement, ClassBuilder> copy = new ClassTransform() {
            public void atStart(ClassBuilder b) { events.add("begin"); }
            public void accept(ClassBuilder b, ClassElement e) {
                if (e instanceof FieldModel) events.add("field");
                if (e instanceof MethodModel) events.add("method");
                b.with(e);
            }
            public void atEnd(ClassBuilder b) { events.add("end"); }
        };
        CompoundElement<ClassElement> elements = model;
        var one = format.build(name, b -> {
            copy.atStart(b);
            var it = elements.iterator();
            while (it.hasNext()) copy.accept(b, observed(ClassElement.class, it.next()));
            copy.atEnd(b);
        });
        var two = format.build(name, b -> {
            ClassFileBuilder<ClassElement, ClassBuilder> builder = b;
            builder.transform(elements, copy);
        });
        assertEquals(List.of("begin", "field", "method", "end", "begin", "field", "method", "end"), events);
        assertArrayEquals(one, two);
        assertTrue(format.verify(two).isEmpty());
    }

    @Test void typeUseAnnotationsRemainOnTheFieldAndMethodReturnAfterCopying() throws Exception {
        try (var input = getClass().getResourceAsStream("ClassfileMetadataTest.class")) {
            var format = ClassFile.of();
            var original = format.parse(input.readAllBytes());
            var copy = format.parse(format.transformClass(original, ClassTransform.ACCEPT_ALL));
            var field = copy.fields().stream().filter(f -> f.fieldName().equalsString("label"))
                    .findFirst().orElseThrow();
            var method = copy.methods().stream().filter(m -> m.methodName().equalsString("text"))
                    .findFirst().orElseThrow();
            var tag = Attributes.runtimeVisibleTypeAnnotations();
            var fieldTag = observed(FieldElement.class, field.findAttribute(tag).orElseThrow());
            var returnTag = observed(MethodElement.class, method.findAttribute(tag).orElseThrow());
            assertTarget(fieldTag, TypeAnnotation.TargetType.FIELD);
            assertTarget(returnTag, TypeAnnotation.TargetType.METHOD_RETURN);
            var read = method.code().orElseThrow().elementStream()
                    .filter(java.lang.classfile.instruction.FieldInstruction.class::isInstance)
                    .findFirst().orElseThrow();
            var access = assertInstanceOf(java.lang.classfile.instruction.FieldInstruction.class,
                    observed(CodeElement.class, read));
            assertEquals(Opcode.GETSTATIC, access.opcode());
            assertEquals(field.fieldName().stringValue(), access.name().stringValue());
        }
    }

    private void assertTarget(ClassFileElement element, TypeAnnotation.TargetType expected) {
        var tags = assertInstanceOf(RuntimeVisibleTypeAnnotationsAttribute.class,
                observed(ClassFileElement.class, element));
        var annotation = tags.annotations().getFirst();
        var target = observed(TypeAnnotation.EmptyTarget.class, annotation.targetInfo());
        assertEquals(expected, target.targetType());
        assertEquals(Tagged.class.descriptorString(), annotation.annotation().className().stringValue());
    }
}
