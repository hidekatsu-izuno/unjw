// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.classfile.*;
import java.lang.classfile.attribute.*;
import java.lang.classfile.instruction.*;
import java.lang.constant.*;
import java.lang.invoke.MethodHandles;
import java.util.*;
import org.junit.jupiter.api.Test;
import static java.lang.constant.ConstantDescs.*;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;

class ClassfileControlFlowTest {
    private static final ClassDesc NAME = ClassDesc.of("others.Generated");
    private static final ClassFile FORMAT = ClassFile.of();

    private CodeAttribute code(byte[] bytes) {
        var model = FORMAT.parse(bytes);
        var method = model.methods().getFirst();
        return method.findAttribute(Attributes.code()).orElseThrow();
    }

    private Class<?> load(byte[] bytes) throws IllegalAccessException {
        return MethodHandles.lookup().defineHiddenClass(bytes, true).lookupClass();
    }

    @Test void bothSwitchFormatsJumpToTheFallbackConstantForMissingKeys() throws Exception {
        for (boolean dense : List.of(true, false)) {
            var bytes = FORMAT.build(NAME, b -> b.withMethodBody("select", MethodTypeDesc.of(CD_String, CD_int),
                    ClassFile.ACC_STATIC, c -> {
                        var fallback = c.newLabel();
                        var match = c.newLabel();
                        var options = List.of(SwitchCase.of(7, match));
                        c.iload(0);
                        if (dense) c.tableswitch(7, 7, fallback, options);
                        else c.lookupswitch(fallback, options);
                        c.labelBinding(match).ldc("match").areturn();
                        c.labelBinding(fallback).ldc("other").areturn();
                    }));
            var body = code(bytes);
            var elements = body.elementList();
            var branch = elements.stream().filter(e -> e instanceof TableSwitchInstruction
                    || e instanceof LookupSwitchInstruction).findFirst().orElseThrow();
            var target = dense ? assertInstanceOf(TableSwitchInstruction.class, branch).defaultTarget()
                    : assertInstanceOf(LookupSwitchInstruction.class, branch).defaultTarget();
            assertEquals(body.codeLength() - 3, body.labelToBci(observed(Label.class, target)));
            List<Object> values = new ArrayList<>();
            for (var element : elements) {
                if (element instanceof ConstantInstruction.LoadConstantInstruction ldc)
                    values.add(ldc.constantEntry().constantValue());
            }
            assertEquals(List.of("match", "other"), values);
            var select = load(bytes).getDeclaredMethod("select", int.class);
            assertEquals("match", select.invoke(null, 7));
            assertEquals("other", select.invoke(null, -1));
            assertEquals("other", select.invoke(null, 8));
        }
    }

    @Test void typedHandlerPrecedesCatchAllAndDebugRangesDescribeTheProtectedCode() throws Exception {
        var list = ClassDesc.of("java.util.List");
        var bytes = FORMAT.build(NAME, b -> b.withMethodBody("size", MethodTypeDesc.of(CD_int, list),
                ClassFile.ACC_STATIC, c -> {
                    var start = c.newBoundLabel();
                    c.aload(0).invokeinterface(list, "size", MethodTypeDesc.of(CD_int)).ireturn();
                    var end = c.newBoundLabel();
                    c.pop().iconst_m1().ireturn();
                    var other = c.newBoundLabel();
                    c.pop().iconst_0().ireturn();
                    var pool = c.constantPool();
                    c.exceptionCatch(start, end, end, pool.classEntry(ClassDesc.of("java.lang.NullPointerException")));
                    c.exceptionCatch(start, end, other, Optional.empty());
                    c.localVariable(0, "items", list, start, end);
                    c.localVariableType(0, pool.utf8Entry("items"), pool.utf8Entry("Ljava/util/List<*>;"), start, end);
                    c.with(CharacterRange.of(start, end, 1025, 1030, CharacterRange.FLAG_STATEMENT));
                }));
        var body = code(bytes);
        var local = body.findAttribute(Attributes.localVariableTable()).orElseThrow().localVariables().getFirst();
        var generic = body.findAttribute(Attributes.localVariableTypeTable()).orElseThrow().localVariableTypes().getFirst();
        assertEquals("items", local.name().stringValue());
        assertEquals("Ljava/util/List<*>;", generic.signature().stringValue());
        assertEquals(local.length(), generic.length());
        var range = body.elementStream().filter(CharacterRange.class::isInstance).findFirst().orElseThrow();
        var marker = assertInstanceOf(CharacterRange.class, observed(PseudoInstruction.class, range));
        assertEquals(1025, marker.characterRangeStart());
        assertEquals(1030, marker.characterRangeEnd());
        assertEquals(local.length(), body.labelToBci(marker.endScope()));
        var size = load(bytes).getDeclaredMethod("size", List.class);
        assertEquals(2, size.invoke(null, List.of(1, 2)));
        assertEquals(-1, size.invoke(null, (Object) null));
        assertEquals(0, size.invoke(null, new ArrayList<>() {
            public int size() { throw new IllegalStateException(); }
        }));
    }

    @Test void legacySubroutineReturnsToTheInstructionAfterJsr() throws Exception {
        var bytes = FORMAT.build(NAME, b -> b.withVersion(ClassFile.JAVA_5_VERSION, 0)
                .withMethodBody("value", MethodTypeDesc.of(CD_int), ClassFile.ACC_STATIC, c -> {
                    var sub = c.newLabel();
                    c.iconst_1().istore(0).with(DiscontinuedInstruction.JsrInstruction.of(sub));
                    c.iload(0).ireturn();
                    c.labelBinding(sub).astore(1).iinc(0, 4).with(DiscontinuedInstruction.RetInstruction.of(1));
                }));
        var ops = code(bytes).elementStream().filter(DiscontinuedInstruction.class::isInstance).toList();
        assertEquals(2, ops.size());
        assertEquals(Opcode.JSR, observed(DiscontinuedInstruction.class, ops.getFirst()).opcode());
        assertEquals(1, assertInstanceOf(DiscontinuedInstruction.RetInstruction.class, ops.getLast()).slot());
        assertEquals(5, load(bytes).getDeclaredMethod("value").invoke(null));
    }

    @Test void nestedGenericTypeAndThrowsClauseRoundTrip() {
        var wildcard = observed(Signature.TypeArg.Unbounded.class, Signature.TypeArg.unbounded());
        var outer = Signature.ClassTypeSig.of(ClassDesc.of("example.Outer"), wildcard);
        var nested = Signature.ClassTypeSig.of(outer, ClassDesc.of("Inner"), Signature.TypeArg.of(
                observed(Signature.RefTypeSig.class, Signature.of(CD_String))));
        assertEquals("Lexample/Outer<*>.Inner<Ljava/lang/String;>;", nested.signatureString());
        assertEquals(nested, Signature.ClassTypeSig.of(outer, "Inner", Signature.TypeArg.of(
                Signature.ClassTypeSig.of(CD_String))));
        var thrown = observed(Signature.ThrowableSig.class, Signature.ClassTypeSig.of(ClassDesc.of("java.io.IOException")));
        var signature = "()" + nested.signatureString() + "^" + thrown.signatureString();
        assertEquals(signature, MethodSignature.parseFrom(signature).signatureString());
    }
}
