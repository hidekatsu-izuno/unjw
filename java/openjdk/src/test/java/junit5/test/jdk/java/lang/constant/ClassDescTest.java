/*
 * Copyright (c) 2018, 2024, Oracle and/or its affiliates. All rights reserved.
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

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.lang.invoke.MethodHandles;
import java.lang.constant.ClassDesc;
import java.lang.constant.ConstantDescs;
import java.lang.reflect.Array;
import java.lang.reflect.Field;
import java.lang.reflect.Modifier;
import java.util.Arrays;
import java.util.List;
import java.util.Map;




/*
 * @test
 * @bug 8215510 8283075 8338544
 * @compile ClassDescTest.java
 * @run testng ClassDescTest
 * @summary unit tests for java.lang.constant.ClassDesc
 */

public class ClassDescTest extends SymbolicDescTest {

    private void testClassDesc(ClassDesc r) throws ReflectiveOperationException {
        testSymbolicDesc(r);

        // Test descriptor accessor, factory, equals
        ValueAssertions.assertValueEquals(r, ClassDesc.ofDescriptor(r.descriptorString()));

        if (!r.descriptorString().equals("V")) {
            ValueAssertions.assertValueEquals(r, r.arrayType().componentType());
            // Commutativity: array -> resolve -> componentType -> toSymbolic
            ValueAssertions.assertValueEquals(r, r.arrayType().resolveConstantDesc(LOOKUP).getComponentType().describeConstable().orElseThrow());
            // Commutativity: resolve -> array -> toSymbolic -> component type
            ValueAssertions.assertValueEquals(r, Array.newInstance(r.resolveConstantDesc(LOOKUP), 0).getClass().describeConstable().orElseThrow().componentType());
        }

        if (r.isArray()) {
            ValueAssertions.assertValueEquals(r, r.componentType().arrayType());
            ValueAssertions.assertValueEquals(r, r.resolveConstantDesc(LOOKUP).getComponentType().describeConstable().orElseThrow().arrayType());
            ValueAssertions.assertValueEquals(r, Array.newInstance(r.componentType().resolveConstantDesc(LOOKUP), 0).getClass().describeConstable().orElseThrow());
        } else {
            Assertions.assertNull(r.componentType());
        }

        if (!r.isClassOrInterface()) {
            ValueAssertions.assertValueEquals(r.packageName(), "");
        }
    }

    private static String classDisplayName(Class<?> c) {
        int arrayLevel = 0;
        while (c.isArray()) {
            arrayLevel++;
            c = c.componentType();
        }
        String name = c.getName();
        String simpleClassName;
        if (c.isPrimitive()) {
            simpleClassName = name;
        } else {
            int lastDot = name.lastIndexOf('.');
            simpleClassName = lastDot == -1 ? name : name.substring(lastDot + 1);
        }
        return simpleClassName + "[]".repeat(arrayLevel);
    }

    private void testClassDesc(ClassDesc r, Class<?> c) throws ReflectiveOperationException {
        testClassDesc(r);

        ValueAssertions.assertValueEquals(r.resolveConstantDesc(LOOKUP), c);
        ValueAssertions.assertValueEquals(c.describeConstable().orElseThrow(), r);
        ValueAssertions.assertValueEquals(ClassDesc.ofDescriptor(c.descriptorString()), r);
        if (r.isArray()) {
            testClassDesc(r.componentType(), c.componentType());
        }
        if (r.isClassOrInterface()) {
            ValueAssertions.assertValueEquals(r.packageName(), c.getPackageName());
        }
        ValueAssertions.assertValueEquals(r.displayName(), classDisplayName(c));
    }

    @org.junit.jupiter.api.Test
    public void testSymbolicDescsConstants() throws ReflectiveOperationException {
        int tested = 0;
        Field[] fields = ConstantDescs.class.getDeclaredFields();
        for (Field f : fields) {
            try {
                if (f.getType().equals(ClassDesc.class)
                    && ((f.getModifiers() & Modifier.STATIC) != 0)
                    && ((f.getModifiers() & Modifier.PUBLIC) != 0)) {
                    ClassDesc cr = (ClassDesc) f.get(null);
                    Class<?> c = cr.resolveConstantDesc(MethodHandles.lookup());
                    testClassDesc(cr, c);
                    ++tested;
                }
            }
            catch (Throwable e) {
                System.out.println(e.getMessage());
                Assertions.fail("Error testing field " + f.getName(), e);
            }
        }

        Assertions.assertTrue(tested > 0);
    }

    @org.junit.jupiter.api.Test
    public void testPrimitiveClassDesc() throws ReflectiveOperationException {
        for (Primitives p : Primitives.values()) {
            List<ClassDesc> descs = List.of(ClassDesc.ofDescriptor(p.descriptor),
                                           p.classDesc,
                                           p.clazz.describeConstable().orElseThrow());
            for (ClassDesc c : descs) {
                testClassDesc(c, p.clazz);
                Assertions.assertTrue(c.isPrimitive());
                ValueAssertions.assertValueEquals(p.descriptor, c.descriptorString());
                ValueAssertions.assertValueEquals(p.name, c.displayName());
                descs.forEach(cc -> ValueAssertions.assertValueEquals(c, cc));
                if (p != Primitives.VOID) {
                    testClassDesc(c.arrayType(), p.arrayClass);
                    ValueAssertions.assertValueEquals(c, p.arrayClass.describeConstable().orElseThrow().componentType());
                    ValueAssertions.assertValueEquals(c, p.classDesc.arrayType().componentType());
                }
            }

            for (Primitives other : Primitives.values()) {
                ClassDesc otherDescr = ClassDesc.ofDescriptor(other.descriptor);
                if (p != other)
                    descs.forEach(c -> ValueAssertions.assertValueNotEquals(c, otherDescr));
                else
                    descs.forEach(c -> ValueAssertions.assertValueEquals(c, otherDescr));
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void testSimpleClassDesc() throws ReflectiveOperationException {

        List<ClassDesc> stringClassDescs = Arrays.asList(ClassDesc.ofDescriptor("Ljava/lang/String;"),
                                                        ClassDesc.ofInternalName("java/lang/String"),
                                                        ClassDesc.of("java.lang", "String"),
                                                        ClassDesc.of("java.lang.String"),
                                                        ClassDesc.of("java.lang.String").arrayType().componentType(),
                                                        String.class.describeConstable().orElseThrow());
        for (ClassDesc r : stringClassDescs) {
            testClassDesc(r, String.class);
            Assertions.assertFalse(r.isPrimitive());
            ValueAssertions.assertValueEquals("Ljava/lang/String;", r.descriptorString());
            ValueAssertions.assertValueEquals("String", r.displayName());
            testClassDesc(r.arrayType(), String[].class);
            testClassDesc(r.arrayType(3), String[][][].class);
            stringClassDescs.forEach(rr -> ValueAssertions.assertValueEquals(r, rr));
        }

        testClassDesc(ClassDesc.of("java.lang.String").arrayType(), String[].class);
        testClassDesc(ClassDesc.of("java.util.Map").nested("Entry"), Map.Entry.class);

        ValueAssertions.assertValueEquals(ClassDesc.of("java.lang.String"), ClassDesc.ofDescriptor("Ljava/lang/String;"));
        ValueAssertions.assertValueEquals(ClassDesc.of("java.lang.String"), ClassDesc.ofInternalName("java/lang/String"));

        ClassDesc thisClassDesc = ClassDesc.ofDescriptor("LClassDescTest;");
        ValueAssertions.assertValueEquals(thisClassDesc, ClassDesc.of("", "ClassDescTest"));
        ValueAssertions.assertValueEquals(thisClassDesc, ClassDesc.of("ClassDescTest"));
        ValueAssertions.assertValueEquals(thisClassDesc.displayName(), "ClassDescTest");
        testClassDesc(thisClassDesc, ClassDescTest.class);
    }

    @org.junit.jupiter.api.Test
    public void testPackageName() {
        ValueAssertions.assertValueEquals("com.foo", ClassDesc.of("com.foo.Bar").packageName());
        ValueAssertions.assertValueEquals("com.foo", ClassDesc.of("com.foo.Bar").nested("Baz").packageName());
        ValueAssertions.assertValueEquals("", ClassDesc.of("Bar").packageName());
        ValueAssertions.assertValueEquals("", ClassDesc.of("Bar").nested("Baz").packageName());
        ValueAssertions.assertValueEquals("", ClassDesc.of("Bar").nested("Baz", "Foo").packageName());

        ValueAssertions.assertValueEquals("", ConstantDescs.CD_int.packageName());
        ValueAssertions.assertValueEquals("", ConstantDescs.CD_int.arrayType().packageName());
        ValueAssertions.assertValueEquals("", ConstantDescs.CD_String.arrayType().packageName());
        ValueAssertions.assertValueEquals("", ClassDesc.of("Bar").arrayType().packageName());
    }

    private void testBadArrayRank(ClassDesc cr) {
        try {
            cr.arrayType(-1);
            Assertions.fail("");
        } catch (IllegalArgumentException e) {
            // good
        }
        try {
            cr.arrayType(0);
            Assertions.fail("");
        } catch (IllegalArgumentException e) {
            // good
        }
    }

    private void testArrayRankOverflow() {
        ClassDesc TwoDArrayDesc =
            String.class.describeConstable().get().arrayType().arrayType();

        try {
            TwoDArrayDesc.arrayType(Integer.MAX_VALUE);
            Assertions.fail("");
        } catch (IllegalArgumentException iae) {
            // Expected
        }
    }


    @org.junit.jupiter.api.Test
    public void testArrayClassDesc() throws ReflectiveOperationException {
        for (String d : basicDescs) {
            ClassDesc a0 = ClassDesc.ofDescriptor(d);
            ClassDesc a1 = a0.arrayType();
            ClassDesc a2 = a1.arrayType();

            testClassDesc(a0);
            testClassDesc(a1);
            testClassDesc(a2);
            Assertions.assertFalse(a0.isArray());
            Assertions.assertTrue(a1.isArray());
            Assertions.assertTrue(a2.isArray());
            Assertions.assertFalse(a1.isPrimitive());
            Assertions.assertFalse(a2.isPrimitive());
            ValueAssertions.assertValueEquals(a0.descriptorString(), d);
            ValueAssertions.assertValueEquals(a1.descriptorString(), "[" + a0.descriptorString());
            ValueAssertions.assertValueEquals(a2.descriptorString(), "[[" + a0.descriptorString());

            Assertions.assertNull(a0.componentType());
            ValueAssertions.assertValueEquals(a0, a1.componentType());
            ValueAssertions.assertValueEquals(a1, a2.componentType());

            ValueAssertions.assertValueNotEquals(a0, a1);
            ValueAssertions.assertValueNotEquals(a1, a2);

            ValueAssertions.assertValueEquals(a1, ClassDesc.ofDescriptor("[" + d));
            ValueAssertions.assertValueEquals(a2, ClassDesc.ofDescriptor("[[" + d));
            ValueAssertions.assertValueEquals(classToDescriptor(a0.resolveConstantDesc(LOOKUP)), a0.descriptorString());
            ValueAssertions.assertValueEquals(classToDescriptor(a1.resolveConstantDesc(LOOKUP)), a1.descriptorString());
            ValueAssertions.assertValueEquals(classToDescriptor(a2.resolveConstantDesc(LOOKUP)), a2.descriptorString());

            testBadArrayRank(ConstantDescs.CD_int);
            testBadArrayRank(ConstantDescs.CD_String);
            testBadArrayRank(ClassDesc.of("Bar"));
            testArrayRankOverflow();
        }
        try {
            ConstantDescs.CD_void.arrayType();
            Assertions.fail("Should throw IAE");
        } catch (IllegalArgumentException iae) {
            // Expected
        }
    }

    @org.junit.jupiter.api.Test
    public void testBadClassDescs() {
        List<String> badDescriptors = List.of("II", "I;", "Q", "L", "",
                                              "java.lang.String", "[]", "Ljava/lang/String",
                                              "Ljava.lang.String;", "java/lang/String", "L;",
                                              "La//b;", "L/a;", "La/;");

        for (String d : badDescriptors) {
            try {
                ClassDesc constant = ClassDesc.ofDescriptor(d);
                Assertions.fail(d);
            }
            catch (IllegalArgumentException e) {
                // good
            }
        }

        List<String> badBinaryNames = List.of("I;", "[]", "Ljava/lang/String",
                "Ljava.lang.String;", "java/lang/String", "");
        for (String d : badBinaryNames) {
            try {
                ClassDesc constant = ClassDesc.of(d);
                Assertions.fail(d);
            } catch (IllegalArgumentException e) {
                // good
            }
        }

        List<String> badInternalNames = List.of("I;", "[]", "[Ljava/lang/String;",
                "Ljava.lang.String;", "java.lang.String", "");
        for (String d : badInternalNames) {
            try {
                ClassDesc constant = ClassDesc.ofInternalName(d);
                Assertions.fail(d);
            } catch (IllegalArgumentException e) {
                // good
            }
        }

        for (Primitives p : Primitives.values()) {
            testBadNestedClasses(ClassDesc.ofDescriptor(p.descriptor), "any");
            testBadNestedClasses(ClassDesc.ofDescriptor(p.descriptor), "any", "other");
        }

        ClassDesc stringDesc = ClassDesc.ofDescriptor("Ljava/lang/String;");
        ClassDesc stringArrDesc = stringDesc.arrayType(255);
        try {
            ClassDesc arrGreaterThan255 = stringArrDesc.arrayType();
            Assertions.fail("can't create an array type descriptor with more than 255 dimensions");
        } catch (IllegalStateException e) {
            // good
        }
        String descWith255ArrayDims = new String(new char[255]).replace('\0', '[');
        try {
            ClassDesc arrGreaterThan255 = ClassDesc.ofDescriptor(descWith255ArrayDims + "[Ljava/lang/String;");
            Assertions.fail("can't create an array type descriptor with more than 255 dimensions");
        } catch (IllegalArgumentException e) {
            // good
        }
        try {
            ClassDesc arrWith255Dims = ClassDesc.ofDescriptor(descWith255ArrayDims + "Ljava/lang/String;");
            arrWith255Dims.arrayType(1);
            Assertions.fail("can't create an array type descriptor with more than 255 dimensions");
        } catch (IllegalArgumentException e) {
            // good
        }
    }

    private void testBadNestedClasses(ClassDesc cr, String firstNestedName, String... moreNestedNames) {
        try {
            cr.nested(firstNestedName, moreNestedNames);
            Assertions.fail("");
        } catch (IllegalStateException e) {
            // good
        }
    }

    @org.junit.jupiter.api.Test
    public void testLangClasses() {
        Double d = 1.0;
        ValueAssertions.assertValueEquals(d.resolveConstantDesc(LOOKUP), d);
        ValueAssertions.assertValueEquals(d.describeConstable().get(), d);

        Integer i = 1;
        ValueAssertions.assertValueEquals(i.resolveConstantDesc(LOOKUP), i);
        ValueAssertions.assertValueEquals(i.describeConstable().get(), i);

        Float f = 1.0f;
        ValueAssertions.assertValueEquals(f.resolveConstantDesc(LOOKUP), f);
        ValueAssertions.assertValueEquals(f.describeConstable().get(), f);

        Long l = 1L;
        ValueAssertions.assertValueEquals(l.resolveConstantDesc(LOOKUP), l);
        ValueAssertions.assertValueEquals(l.describeConstable().get(), l);

        String s = "";
        ValueAssertions.assertValueEquals(s.resolveConstantDesc(LOOKUP), s);
        ValueAssertions.assertValueEquals(s.describeConstable().get(), s);
    }

    @org.junit.jupiter.api.Test
    public void testNullNestedClasses() {
        ClassDesc cd = ClassDesc.of("Bar");
        try {
            cd.nested(null);
            Assertions.fail("");
        } catch (NullPointerException e) {
            // good
        }

        try {
            cd.nested("good", null);
            Assertions.fail("");
        } catch (NullPointerException e) {
            // good
        }

        try {
            cd.nested("good", "goodToo", null);
            Assertions.fail("");
        } catch (NullPointerException e) {
            // good
        }
    }
}
