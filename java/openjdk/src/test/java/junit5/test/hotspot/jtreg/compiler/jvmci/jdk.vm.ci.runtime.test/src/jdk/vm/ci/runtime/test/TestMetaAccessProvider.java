/*
 * Copyright (c) 2012, 2021, Oracle and/or its affiliates. All rights reserved.
 * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.
 *
 * This code is free software; you can redistribute it and/or modify it
 * under the terms of the GNU General Public License version 2 only, as
 * published by the Free Software Foundation.
 *
 * This code is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
 * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License
 * version 2 for more details (a copy is included in the LICENSE file that
 * accompanied this code).
 *
 * You should have received a copy of the GNU General Public License version
 * 2 along with this work; if not, write to the Free Software Foundation,
 * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.
 *
 * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA
 * or visit www.oracle.com if you need additional information or have any
 * questions.
 */

/**
 * @test
 * @requires vm.jvmci
 * @library ../../../../../
 * @modules jdk.internal.vm.ci/jdk.vm.ci.meta
 *          jdk.internal.vm.ci/jdk.vm.ci.runtime
 *          java.base/jdk.internal.misc
 * @run junit/othervm -XX:+UnlockExperimentalVMOptions -XX:+EnableJVMCI -XX:-UseJVMCICompiler jdk.vm.ci.runtime.test.TestMetaAccessProvider
 */

package jdk.vm.ci.runtime.test;

import static jdk.vm.ci.meta.MetaUtil.toInternalName;

import java.lang.reflect.Field;
import java.lang.reflect.Method;



import jdk.vm.ci.meta.DeoptimizationAction;
import jdk.vm.ci.meta.DeoptimizationReason;
import jdk.vm.ci.meta.JavaConstant;
import jdk.vm.ci.meta.JavaKind;
import jdk.vm.ci.meta.MetaAccessProvider;
import jdk.vm.ci.meta.ResolvedJavaField;
import jdk.vm.ci.meta.ResolvedJavaMethod;
import jdk.vm.ci.meta.ResolvedJavaType;
import jdk.vm.ci.meta.Signature;

/**
 * Tests for {@link MetaAccessProvider}.
 */
public class TestMetaAccessProvider extends TypeUniverse {
    private static final DeoptimizationAction DEOPT_ACTION = DeoptimizationAction.InvalidateRecompile;
    private static final DeoptimizationReason DEOPT_REASON = DeoptimizationReason.Aliasing;
    private static final int INT_23BITS_SET = 0x7FFFFF;
    private static final int[] DEBUG_IDS = new int[]{0, 1, 42, INT_23BITS_SET};
    private static final int[] VALID_ENCODED_VALUES = new int[]{
                    metaAccess.encodeDeoptActionAndReason(DEOPT_ACTION, DEOPT_REASON, DEBUG_IDS[0]).asInt(),
                    metaAccess.encodeDeoptActionAndReason(DEOPT_ACTION, DEOPT_REASON, DEBUG_IDS[1]).asInt(),
                    metaAccess.encodeDeoptActionAndReason(DEOPT_ACTION, DEOPT_REASON, DEBUG_IDS[2]).asInt(),
                    metaAccess.encodeDeoptActionAndReason(DEOPT_ACTION, DEOPT_REASON, DEBUG_IDS[3]).asInt()
    };

    private static boolean isHiddenClass(Class<?> cls) {
        if (cls.isHidden()) {
            return true;
        }

        // Check array of hidden type.
        while (cls.getComponentType() != null) {
            cls = cls.getComponentType();
        }
        if (cls.isHidden()) {
            return true;
        }
        return false;
    }

    @org.junit.jupiter.api.Test
    public void lookupJavaTypeTest() {
        for (Class<?> c : classes) {
            ResolvedJavaType type = metaAccess.lookupJavaType(c);
            org.junit.jupiter.api.Assertions.assertNotNull(type, c.toString());
            if (!isHiddenClass(c)) {
                org.junit.jupiter.api.Assertions.assertEquals(type.getName(), toInternalName(c.getName()), c.toString());
                org.junit.jupiter.api.Assertions.assertEquals(type.getName(), toInternalName(type.toJavaName()), c.toString());
                org.junit.jupiter.api.Assertions.assertEquals(c.getName(), type.toClassName(), c.toString());
                if (!type.isArray()) {
                    org.junit.jupiter.api.Assertions.assertEquals(c.getName(), type.toJavaName(), c.toString());
                }
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void lookupJavaTypeNegativeTest() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            metaAccess.lookupJavaType((Class<?>) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void lookupJavaTypesTest() {
        ResolvedJavaType[] result = metaAccess.lookupJavaTypes(classes.toArray(new Class<?>[classes.size()]));
        int counter = 0;
        for (Class<?> aClass : classes) {
            if (!isHiddenClass(aClass)) {
                org.junit.jupiter.api.Assertions.assertEquals(result[counter].toClassName(), aClass.getName(), "Unexpected javaType: " + result[counter] + " while expecting of class: " + aClass);
            }
            counter++;
        }
    }

    @org.junit.jupiter.api.Test
    public void lookupJavaTypesNegative1Test() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            org.junit.jupiter.api.Assertions.assertNull(metaAccess.lookupJavaTypes(null), "Expected null");
        });
    }

    @org.junit.jupiter.api.Test
    public void lookupJavaTypesNegative2Test() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ResolvedJavaType[] result = metaAccess.lookupJavaTypes(new Class<?>[]{null, null, null});
            for (ResolvedJavaType aType : result) {
                org.junit.jupiter.api.Assertions.assertNull(aType, "Expected null javaType");
            }
            result = metaAccess.lookupJavaTypes(new Class<?>[]{String.class, String.class});
            org.junit.jupiter.api.Assertions.assertEquals(result[0].getClass(), result[1].getClass(), "Results not equals");
            org.junit.jupiter.api.Assertions.assertEquals(result[0].getClass(), String.class, "Result is not String.class");
        });
    }

    @org.junit.jupiter.api.Test
    public void lookupJavaMethodTest() {
        for (Class<?> c : classes) {
            for (Method reflect : c.getDeclaredMethods()) {
                ResolvedJavaMethod method = metaAccess.lookupJavaMethod(reflect);
                org.junit.jupiter.api.Assertions.assertNotNull(method);
                org.junit.jupiter.api.Assertions.assertTrue(method.getDeclaringClass().equals(metaAccess.lookupJavaType(reflect.getDeclaringClass())));
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void lookupJavaMethodNegativeTest() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            metaAccess.lookupJavaMethod(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void lookupJavaFieldTest() {
        for (Class<?> c : classes) {
            for (Field reflect : c.getDeclaredFields()) {
                ResolvedJavaField field = metaAccess.lookupJavaField(reflect);
                org.junit.jupiter.api.Assertions.assertNotNull(field);
                org.junit.jupiter.api.Assertions.assertTrue(field.getDeclaringClass().equals(metaAccess.lookupJavaType(reflect.getDeclaringClass())));
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void lookupJavaTypeConstantTest() {
        for (ConstantValue cv : constants()) {
            JavaConstant c = cv.value;
            if (c.getJavaKind() == JavaKind.Object && !c.isNull()) {
                Object o = cv.boxed;
                ResolvedJavaType type = metaAccess.lookupJavaType(c);
                org.junit.jupiter.api.Assertions.assertNotNull(type);
                org.junit.jupiter.api.Assertions.assertTrue(type.equals(metaAccess.lookupJavaType(o.getClass())));
            } else {
                org.junit.jupiter.api.Assertions.assertEquals(metaAccess.lookupJavaType(c), null);
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void lookupJavaTypeConstantNegativeTest() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            metaAccess.lookupJavaType((JavaConstant) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void getMemorySizeTest() {
        for (ConstantValue cv : constants()) {
            JavaConstant c = cv.value;
            if (c.getJavaKind() == JavaKind.Illegal) {
                continue;
            }
            long memSize = metaAccess.getMemorySize(c);
            if (c.isNull()) {
                org.junit.jupiter.api.Assertions.assertEquals(memSize, 0L, "Expected size = 0 for null");
            } else {
                org.junit.jupiter.api.Assertions.assertTrue(memSize != 0L, "Expected size != 0 for " + cv);
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void getMemorySizeNegativeTest() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            metaAccess.getMemorySize(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void parseMethodDescriptorTest() {
        for (String retType : new String[]{"V", "Z", "Ljava/lang/String;"}) {
            for (String paramTypes : new String[]{"", "B",
                            "Ljava/lang/String;", "JLjava/lang/String;",
                            "Ljava/lang/String;F",
                            "[Ljava/lang/String;ZBCDFIJLS[ILjava/lang/Object;"}) {
                String signature = "(" + paramTypes + ")" + retType;
                Signature result = metaAccess.parseMethodDescriptor(signature);
                org.junit.jupiter.api.Assertions.assertEquals(result.toMethodDescriptor(), signature, "Expected signatures to be equal");
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void parseMethodDescriptorNegativeNullTest() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            metaAccess.parseMethodDescriptor(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void encodeDeoptActionAndReasonNegative1Test() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            metaAccess.encodeDeoptActionAndReason(null, DeoptimizationReason.Aliasing, 0);
    
        });
    }

    @org.junit.jupiter.api.Test
    public void encodeDeoptActionAndReasonNegative2Test() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            metaAccess.encodeDeoptActionAndReason(DeoptimizationAction.InvalidateRecompile, null, 0);
        });
    }

    @org.junit.jupiter.api.Test
    public void decodeDeoptReasonTest() {
        for (int encoded : VALID_ENCODED_VALUES) {
            JavaConstant value = JavaConstant.forInt(encoded);
            DeoptimizationReason reason = metaAccess.decodeDeoptReason(value);
            org.junit.jupiter.api.Assertions.assertEquals(reason, DEOPT_REASON, "Expected equal reasons");
        }
    }

    @org.junit.jupiter.api.Test
    public void decodeDeoptReasonNegative1Test() {
        int encoded = 42;
        JavaConstant value = JavaConstant.forInt(encoded);
        metaAccess.decodeDeoptReason(value);
    }

    @org.junit.jupiter.api.Test
    public void decodeDeoptReasonNegative2Test() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            metaAccess.decodeDeoptReason(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void decodeDeoptActionTest() {
        for (int encoded : VALID_ENCODED_VALUES) {
            JavaConstant value = JavaConstant.forInt(encoded);
            DeoptimizationAction action = metaAccess.decodeDeoptAction(value);
            org.junit.jupiter.api.Assertions.assertEquals(action, DEOPT_ACTION, "Expected equal actions");
        }
    }

    @org.junit.jupiter.api.Test
    public void decodeDeoptActionNegative1Test() {
        int encoded = 123456789;
        JavaConstant value = JavaConstant.forInt(encoded);
        metaAccess.decodeDeoptAction(value);
    }

    @org.junit.jupiter.api.Test
    public void decodeDeoptActionNegative2Test() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            metaAccess.decodeDeoptAction(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void decodeDebugIdTest() {
        for (int i = 0; i < VALID_ENCODED_VALUES.length; i++) {
            JavaConstant value = JavaConstant.forInt(VALID_ENCODED_VALUES[i]);
            org.junit.jupiter.api.Assertions.assertEquals(metaAccess.decodeDebugId(value), DEBUG_IDS[i], "Unexpected debugId");
        }
    }

    @org.junit.jupiter.api.Test
    public void parseSignatureTest() {
        for (String badSig : new String[]{"", "()", "(", "()Vextra", "()E", "(E)", "(Ljava.lang.Object;)V"}) {
            try {
                metaAccess.parseMethodDescriptor(badSig);
                throw new AssertionError("Expected signature to be invalid: " + badSig);
            } catch (IllegalArgumentException e) {
            }
        }
    }
}
