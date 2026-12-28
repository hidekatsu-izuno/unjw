/*
 * Copyright (c) 2016, 2018, Oracle and/or its affiliates. All rights reserved.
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

/* @test
 * @bug 8150782 8207027 8266269
 * @compile TestAccessClass.java TestCls.java p/Foo.java q/Bar.java
 * @run testng/othervm -ea -esa test.java.lang.invoke.TestAccessClass
 */
package test.java.lang.invoke;

import java.lang.invoke.*;
import java.lang.reflect.Modifier;

import p.Foo;
import q.Bar;

import static java.lang.invoke.MethodHandles.*;



@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class TestAccessClass {

    private static boolean initializedClass1;

    private static class Class1 {
        static {
            initializedClass1 = true;
        }
    }

    @org.junit.jupiter.api.Test
    public void initializerNotRun() throws IllegalAccessException {
        lookup().accessClass(Class1.class);
        org.junit.jupiter.api.Assertions.assertFalse(initializedClass1);
    }

    @org.junit.jupiter.api.Test
    public void returnsSameClassInSamePackage() throws IllegalAccessException {
        Class<?> aClass = lookup().accessClass(Class1.class);
        org.junit.jupiter.api.Assertions.assertEquals(Class1.class, aClass);
    }

    @org.junit.jupiter.api.Test
    public void returnsSameArrayClassInSamePackage() throws IllegalAccessException {
        Class<?> aClass = lookup().accessClass(Class1[].class);
        org.junit.jupiter.api.Assertions.assertEquals(Class1[].class, aClass);
    }

    
    Object[][] illegalAccessAccess() {
        return new Object[][] {
                {publicLookup(), Class1.class},
                {publicLookup(), TestCls.getPrivateSIC()}
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("illegalAccessAccess")
    public void illegalAccessExceptionTest(Lookup lookup, Class<?> klass) throws IllegalAccessException {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalAccessException.class, () -> {
            lookup.accessClass(klass);
        });
    }

    @org.junit.jupiter.api.Test
    public void okAccess() throws IllegalAccessException {
        lookup().accessClass(TestCls.getPrivateSIC());
    }

    /**
     * Verify that a protected Q is as accessible as a public Q during linkage
     * (see JLS 15.12.4.3).
     */
    @org.junit.jupiter.api.Test
    public void protectedInnerClass() throws Throwable {
        lookup().accessClass(Bar.T_CLS);
        lookup().accessClass(Bar.T_ARRAY_CLS);
        MethodHandle mh = lookup().findStatic(Bar.class, "meth", MethodType.methodType(void.class, Bar.T_ARRAY_CLS));
        mh.invoke(null);
    }

    @org.junit.jupiter.api.Test
    public void illegalArgument() throws IllegalAccessException {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            lookup().accessClass(null);
        });
    }
}
