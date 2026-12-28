/*
 * Copyright (c) 2018, Oracle and/or its affiliates. All rights reserved.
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
import java.lang.invoke.TypeDescriptor;
import java.lang.constant.ClassDesc;



import static java.lang.constant.ConstantDescs.*;

/**
 * @test
 * @compile TypeDescriptorTest.java
 * @run testng TypeDescriptorTest
 * @summary unit tests for implementations of java.lang.invoke.TypeDescriptor
 */

public class TypeDescriptorTest {
    private<F extends TypeDescriptor.OfField<F>> void testArray(F f, boolean isArray, F component, F array) {
        if (isArray) {
            Assertions.assertTrue(f.isArray());
            ValueAssertions.assertValueEquals(f.arrayType(), array);
            ValueAssertions.assertValueEquals(f.componentType(), component);
        }
        else {
            Assertions.assertFalse(f.isArray());
            ValueAssertions.assertValueEquals(f.arrayType(), array);
            Assertions.assertNull(f.componentType());
        }
    }

    @org.junit.jupiter.api.Test
    public void testClass() {
        testArray(int.class, false, null, int[].class);
        testArray(int[].class, true, int.class, int[][].class);
        testArray(int[][].class, true, int[].class, int[][][].class);
        testArray(String.class, false, null, String[].class);
        testArray(String[].class, true, String.class, String[][].class);
        testArray(String[][].class, true, String[].class, String[][][].class);

        Assertions.assertTrue(int.class.isPrimitive());
        Assertions.assertFalse(int[].class.isPrimitive());
        Assertions.assertFalse(String.class.isPrimitive());
        Assertions.assertFalse(String[].class.isPrimitive());
    }

    @org.junit.jupiter.api.Test
    public void testClassDesc() {

        testArray(CD_int, false, null, CD_int.arrayType());
        testArray(CD_int.arrayType(), true, CD_int, CD_int.arrayType(2));
        testArray(CD_int.arrayType(2), true, CD_int.arrayType(), CD_int.arrayType(3));
        testArray(CD_String, false, null, CD_String.arrayType());
        testArray(CD_String.arrayType(), true, CD_String, CD_String.arrayType(2));
        testArray(CD_String.arrayType(2), true, CD_String.arrayType(), CD_String.arrayType(3));

        Assertions.assertTrue(CD_int.isPrimitive());
        Assertions.assertFalse(CD_int.arrayType().isPrimitive());
        Assertions.assertFalse(CD_String.isPrimitive());
        Assertions.assertFalse(CD_String.arrayType().isPrimitive());
    }

}
