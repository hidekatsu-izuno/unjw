// SPDX-License-Identifier: Apache-2.0

package others;

import java.lang.classfile.*;
import java.lang.classfile.TypeAnnotation.TargetInfo;
import java.lang.classfile.constantpool.ConstantPoolBuilder;
import java.lang.constant.ClassDesc;
import java.lang.constant.MethodTypeDesc;
import java.util.List;
import org.junit.jupiter.api.Test;
import static java.lang.classfile.TypeAnnotation.TargetType.*;
import static java.lang.constant.ConstantDescs.*;
import static org.junit.jupiter.api.Assertions.*;

class ClassfileAnnotationTest {
    private final ConstantPoolBuilder pool = ConstantPoolBuilder.of();

    @Test
    void integerEntriesResolveToTheirDeclaredTypes() {
        var flag = AnnotationValue.ofBoolean(true);
        assertTrue(flag.booleanValue());
        assertEquals(Boolean.TRUE, flag.resolvedValue());
        var octet = AnnotationValue.ofByte((byte) -128);
        assertEquals(Byte.valueOf(Byte.MIN_VALUE), octet.resolvedValue());
        var small = AnnotationValue.ofShort(Short.MIN_VALUE);
        assertEquals(Short.MIN_VALUE, small.shortValue());
        assertEquals(Short.MIN_VALUE, small.constant().intValue());
        assertEquals(Short.valueOf(Short.MIN_VALUE), small.resolvedValue());
        var letter = AnnotationValue.ofChar(pool.intEntry(0xFFFF));
        assertEquals(65535, letter.constant().intValue());
        assertEquals('\uFFFF', letter.charValue());
        assertEquals(Character.valueOf('\uFFFF'), letter.resolvedValue());
        assertEquals('Ω', AnnotationValue.ofChar('Ω').charValue());
        var integer = AnnotationValue.ofInt(pool.intEntry(-123));
        assertEquals(Integer.valueOf(-123), integer.resolvedValue());
    }

    @Test
    void wideValuesAndSignedZeroSurviveResolution() {
        var wide = AnnotationValue.ofLong(pool.longEntry(Long.MAX_VALUE));
        assertEquals(Long.MAX_VALUE, wide.longValue());
        assertEquals(Long.valueOf(Long.MAX_VALUE), wide.resolvedValue());
        var negative = AnnotationValue.ofFloat(pool.floatEntry(-0.0f));
        assertEquals(-0.0f, negative.floatValue());
        assertEquals(Float.valueOf(-0.0f), negative.resolvedValue());
        var fraction = AnnotationValue.ofDouble(pool.doubleEntry(0.125));
        assertEquals(0.125, fraction.doubleValue());
        assertEquals(Double.valueOf(0.125), fraction.resolvedValue());
    }

    @Test
    void classEnumAndNestedAnnotationKeepTheirSymbols() {
        var text = AnnotationValue.ofString(pool.utf8Entry("東京"));
        assertEquals("東京", text.constant().stringValue());
        assertEquals("東京", text.resolvedValue());
        assertEquals("sample", AnnotationValue.ofString("sample").stringValue());
        assertEquals(CD_String, AnnotationValue.ofClass(pool.utf8Entry("Ljava/lang/String;")).classSymbol());
        assertEquals("[I", AnnotationValue.ofClass(CD_int.arrayType()).className().stringValue());
        ClassDesc policy = ClassDesc.of("java.lang.annotation.RetentionPolicy");
        var item = AnnotationValue.ofEnum(policy, "RUNTIME");
        assertEquals(policy, item.classSymbol());
        assertEquals("RUNTIME", item.constantName().stringValue());
        var nested = Annotation.of(ClassDesc.of("java.lang.annotation.Retention"),
                AnnotationElement.of("value", item));
        assertEquals(nested, AnnotationValue.ofAnnotation(nested).annotation());
    }

    @Test
    void declarationTargetsKeepIndicesAndKinds() {
        assertEquals(2, TargetInfo.ofClassTypeParameter(2).typeParameterIndex());
        assertEquals(1, TargetInfo.ofMethodTypeParameter(1).typeParameterIndex());
        assertEquals(3, TargetInfo.ofClassExtends(3).supertypeIndex());
        var bound = TargetInfo.ofTypeParameterBound(METHOD_TYPE_PARAMETER_BOUND, 2, 4);
        assertEquals(2, bound.typeParameterIndex());
        assertEquals(4, bound.boundIndex());
        assertEquals(CLASS_TYPE_PARAMETER_BOUND, TargetInfo.ofClassTypeParameterBound(1, 2).targetType());
        assertEquals(METHOD_RETURN, TargetInfo.ofMethodReturn().targetType());
        assertEquals(METHOD_RECEIVER, TargetInfo.ofMethodReceiver().targetType());
        assertEquals(5, TargetInfo.ofMethodFormalParameter(5).formalParameterIndex());
        assertEquals(6, TargetInfo.ofThrows(6).throwsTargetIndex());
        assertEquals(RESOURCE_VARIABLE, TargetInfo.ofVariable(RESOURCE_VARIABLE, List.of()).targetType());
    }

    @Test
    void codeTargetsRetainTheOriginalInstructionLabel() {
        ClassFile.of().build(ClassDesc.of("test.Targets"), builder ->
                builder.withMethodBody("sample", MethodTypeDesc.of(CD_void), ClassFile.ACC_STATIC, code -> {
                    Label label = code.newBoundLabel();
                    assertSame(label, TargetInfo.ofOffset(INSTANCEOF, label).target());
                    assertEquals(NEW, TargetInfo.ofNewExpr(label).targetType());
                    assertEquals(CONSTRUCTOR_REFERENCE, TargetInfo.ofConstructorReference(label).targetType());
                    assertEquals(METHOD_REFERENCE, TargetInfo.ofMethodReference(label).targetType());
                    assertSame(label, TargetInfo.ofTypeArgument(CAST, label, 2).target());
                    assertEquals(1, TargetInfo.ofConstructorInvocationTypeArgument(label, 1).typeArgumentIndex());
                    assertEquals(2, TargetInfo.ofMethodInvocationTypeArgument(label, 2).typeArgumentIndex());
                    assertEquals(3, TargetInfo.ofConstructorReferenceTypeArgument(label, 3).typeArgumentIndex());
                    assertEquals(4, TargetInfo.ofMethodReferenceTypeArgument(label, 4).typeArgumentIndex());
                    code.return_();
                }));
    }
}
