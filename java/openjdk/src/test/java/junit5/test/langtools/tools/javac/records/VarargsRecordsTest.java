/*
 * Copyright (c) 2019, 2020, Oracle and/or its affiliates. All rights reserved.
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
import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.lang.reflect.Parameter;



/**
 * @test
 * @bug 8246774
 * @summary test for varargs record components
 * @run testng VarargsRecordsTest
 */

public class VarargsRecordsTest {
    public record RI(int... xs) { }
    public record RII(int x, int... xs) { }
    public record RX(int[] xs) { }

    RI r1 = new RI();
    RI r2 = new RI(1);
    RI r3 = new RI(1, 2);
    RII r4 = new RII(1);
    RII r5 = new RII(1, 2);
    RII r6 = new RII(1, 2, 3);

    @org.junit.jupiter.api.Test
    public void assertVarargsInstances() {
        ValueAssertions.assertValueEquals(r1.xs.length, 0);
        ValueAssertions.assertValueEquals(r2.xs.length, 1);
        ValueAssertions.assertValueEquals(r3.xs.length, 2);
        ValueAssertions.assertValueEquals(r4.xs.length, 0);
        ValueAssertions.assertValueEquals(r5.xs.length, 1);
        ValueAssertions.assertValueEquals(r6.xs.length, 2);

        ValueAssertions.assertValueEquals(r2.xs[0], 1);
        ValueAssertions.assertValueEquals(r3.xs[0], 1);
        ValueAssertions.assertValueEquals(r3.xs[1], 2);

        ValueAssertions.assertValueEquals(r5.xs[0], 2);
        ValueAssertions.assertValueEquals(r6.xs[0], 2);
        ValueAssertions.assertValueEquals(r6.xs[1], 3);
    }

    @org.junit.jupiter.api.Test
    public void testMembers() throws ReflectiveOperationException {
        Constructor c = RI.class.getConstructor(int[].class);
        Assertions.assertNotNull(c);
        Assertions.assertTrue(c.isVarArgs());
        Parameter[] parameters = c.getParameters();
        ValueAssertions.assertValueEquals(parameters.length, 1);
        ValueAssertions.assertValueEquals(parameters[0].getName(), "xs");

        RI ri = (RI) c.newInstance(new int[]{1, 2});
        ValueAssertions.assertValueEquals(ri.xs()[0], 1);
        ValueAssertions.assertValueEquals(ri.xs()[1], 2);

        Field xsField = RI.class.getDeclaredField("xs");
        ValueAssertions.assertValueEquals(xsField.getType(), int[].class);
        ValueAssertions.assertValueEquals((xsField.getModifiers() & Modifier.STATIC), 0);
        Assertions.assertTrue((xsField.getModifiers() & Modifier.PRIVATE) != 0);
        Assertions.assertTrue((xsField.getModifiers() & Modifier.FINAL) != 0);
        ValueAssertions.assertValueEquals(((int[]) xsField.get(ri))[0], 1);

        Method xsMethod = RI.class.getDeclaredMethod("xs");
        ValueAssertions.assertValueEquals(xsMethod.getReturnType(), int[].class);
        ValueAssertions.assertValueEquals(xsMethod.getParameterCount(), 0);
        ValueAssertions.assertValueEquals((xsMethod.getModifiers() & (Modifier.PRIVATE | Modifier.PROTECTED | Modifier.STATIC | Modifier.ABSTRACT)), 0);
        ValueAssertions.assertValueEquals(((int[]) xsMethod.invoke(ri))[0], 1);
    }

    @org.junit.jupiter.api.Test
    public void testNotVarargs() throws ReflectiveOperationException {
        Constructor c = RX.class.getConstructor(int[].class);
        Assertions.assertFalse(c.isVarArgs());
    }
}
