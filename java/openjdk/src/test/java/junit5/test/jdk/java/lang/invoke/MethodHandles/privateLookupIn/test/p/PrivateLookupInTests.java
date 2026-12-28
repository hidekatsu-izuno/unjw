/*
 * Copyright (c) 2016, 2019, Oracle and/or its affiliates. All rights reserved.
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
package p;

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodHandles.Lookup;
import java.lang.reflect.Modifier;

import static java.lang.invoke.MethodHandles.Lookup.*;




/**
 * Unit tests for MethodHandles.privateLookupIn
 */

@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)

public class PrivateLookupInTests {
    /**
     * A public and non-public types in the test module but in a different
     * package to the test class.
     *
     * package p.internal;
     * public class PublicType {
     * }
     *
     * package p.internal;
     * class NonPublicType {
     *     private static final Object obj = ...
     * }
     */
    private Class<?> publicType;
    private Class<?> nonPublicType;

    // initialize and sanity check publicType/nonPublicType
    @org.junit.jupiter.api.BeforeAll
    public void init() throws Exception {
        publicType = Class.forName("p.internal.PublicType");
        Assertions.assertTrue(this.getClass().getModule() == publicType.getModule());
        ValueAssertions.assertValueNotEquals(this.getClass().getPackageName(), publicType.getPackageName());
        Assertions.assertTrue(Modifier.isPublic(publicType.getModifiers()));

        nonPublicType = Class.forName("p.internal.NonPublicType");
        Assertions.assertTrue(this.getClass().getModule() == nonPublicType.getModule());
        ValueAssertions.assertValueNotEquals(this.getClass().getPackageName(), nonPublicType.getPackageName());
        Assertions.assertFalse(Modifier.isPublic(nonPublicType.getModifiers()));
    }

    // Invoke MethodHandles.privateLookupIn with a full-power caller
    @org.junit.jupiter.api.Test
    public void testAllAccessCallerSameModule() throws Throwable {
        Lookup lookup = MethodHandles.privateLookupIn(nonPublicType, MethodHandles.lookup());
        Assertions.assertTrue(lookup.lookupClass() == nonPublicType);
        Assertions.assertTrue(lookup.hasFullPrivilegeAccess());
        Assertions.assertTrue((lookup.lookupModes() & ORIGINAL) == 0);

        // get obj field
        MethodHandle mh = lookup.findStaticGetter(nonPublicType, "obj", Object.class);
        Object obj = mh.invokeExact();
    }

    // Invoke MethodHandles.privateLookupIn with a reduced-power caller
    @org.junit.jupiter.api.Test
    public void testReducedAccessCallerSameModule() throws Throwable {
        Assertions.assertThrows(IllegalAccessException.class, () -> {
            Lookup caller = MethodHandles.lookup().dropLookupMode(PACKAGE);
            Assertions.assertTrue((caller.lookupModes() & PRIVATE) == 0);
            Assertions.assertTrue((caller.lookupModes() & PACKAGE) == 0);
            Assertions.assertTrue((caller.lookupModes() & MODULE) != 0);
            Assertions.assertTrue((caller.lookupModes() & ORIGINAL) == 0);
    
            Lookup lookup = MethodHandles.privateLookupIn(nonPublicType, caller);
        });
    }

    // Invoke MethodHandles.privateLookupIn with the public lookup as caller
    @org.junit.jupiter.api.Test
    public void testPublicLookupSameModule() throws Exception {
        Assertions.assertThrows(IllegalAccessException.class, () -> {
            Lookup caller = MethodHandles.publicLookup();
            Lookup lookup = MethodHandles.privateLookupIn(publicType, caller);
        });
    }

    // test reads m1, open module m1 containing p1
    @org.junit.jupiter.api.Test
    public void testTargetClassInOpenModule() throws Throwable {
        // m1/p1.Type
        Class<?> clazz = Class.forName("p1.Type");
        ValueAssertions.assertValueEquals(clazz.getModule().getName(), "m1");

        // ensure that this module reads m1
        Module thisModule = getClass().getModule();
        Module m1 = clazz.getModule();
        thisModule.addReads(clazz.getModule());
        Assertions.assertTrue(m1.isOpen("p1", thisModule));

        Lookup lookup = MethodHandles.privateLookupIn(clazz, MethodHandles.lookup());
        Assertions.assertTrue(lookup.lookupClass() == clazz);
        Assertions.assertTrue((lookup.lookupModes() & PRIVATE) == PRIVATE);
        Assertions.assertTrue((lookup.lookupModes() & MODULE) == 0);

        // get obj field
        MethodHandle mh = lookup.findStaticGetter(clazz, "obj", Object.class);
        Object obj = mh.invokeExact();
    }

    // test target class in unnamed module
    @org.junit.jupiter.api.Test
    public void testTargetClassInUnnamedModule() throws Throwable {
        Class<?> clazz = Class.forName("Unnamed");
        Assertions.assertFalse(clazz.getModule().isNamed());

        // thisModule does not read the unnamed module
        Module thisModule = getClass().getModule();
        Assertions.assertFalse(thisModule.canRead(clazz.getModule()));
        try {
            MethodHandles.privateLookupIn(clazz, MethodHandles.lookup());
            Assertions.assertTrue(false);
        } catch (IllegalAccessException expected) { }

        // thisModule reads the unnamed module
        thisModule.addReads(clazz.getModule());
        Lookup lookup = MethodHandles.privateLookupIn(clazz, MethodHandles.lookup());
        Assertions.assertTrue(lookup.lookupClass() == clazz);
        Assertions.assertTrue((lookup.lookupModes() & PRIVATE) == PRIVATE);
        Assertions.assertTrue((lookup.lookupModes() & MODULE) == 0);
    }

    // test does not read m2, m2 opens p2 to test
    @org.junit.jupiter.api.Test
    public void testCallerDoesNotRead() throws Throwable {
        Assertions.assertThrows(IllegalAccessException.class, () -> {
            // m2/p2.Type
            Class<?> clazz = Class.forName("p2.Type");
            ValueAssertions.assertValueEquals(clazz.getModule().getName(), "m2");
    
            Module thisModule = getClass().getModule();
            Module m2 = clazz.getModule();
            Assertions.assertFalse(thisModule.canRead(m2));
            Assertions.assertTrue(m2.isOpen("p2", thisModule));
    
            Lookup lookup = MethodHandles.privateLookupIn(clazz, MethodHandles.lookup());
        });
    }

    // test reads m3, m3 does not open p3 to test
    @org.junit.jupiter.api.Test
    public void testNotOpenToCaller() throws Throwable {
        Assertions.assertThrows(IllegalAccessException.class, () -> {
            // m3/p2.Type
            Class<?> clazz = Class.forName("p3.Type");
            ValueAssertions.assertValueEquals(clazz.getModule().getName(), "m3");
    
            Module thisModule = getClass().getModule();
            Module m3 = clazz.getModule();
            thisModule.addReads(clazz.getModule());
            Assertions.assertFalse(m3.isOpen("p3", thisModule));
    
            Lookup lookup = MethodHandles.privateLookupIn(clazz, MethodHandles.lookup());
        });
    }

    // Invoke MethodHandles.privateLookupIn with a primitive class
    @org.junit.jupiter.api.Test
    public void testPrimitiveClassAsTargetClass() throws Exception {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            MethodHandles.privateLookupIn(int.class, MethodHandles.lookup());
        });
    }

    // Invoke MethodHandles.privateLookupIn with an array class
    @org.junit.jupiter.api.Test
    public void testArrayClassAsTargetClass() throws Exception {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            MethodHandles.privateLookupIn(PrivateLookupInTests[].class, MethodHandles.lookup());
        });
    }

    // Invoke MethodHandles.privateLookupIn with a primitive array class
    @org.junit.jupiter.api.Test
    public void testPrimitiveArrayClassAsTargetClass() throws Exception {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            MethodHandles.privateLookupIn(int[].class, MethodHandles.lookup());
        });
    }

    // Invoke MethodHandles.privateLookupIn with null
    @org.junit.jupiter.api.Test
    public void testNullTargetClass() throws Exception {
        Assertions.assertThrows(NullPointerException.class, () -> {
            MethodHandles.privateLookupIn(null, MethodHandles.lookup());
        });
    }

    // Invoke MethodHandles.privateLookupIn with null
    @org.junit.jupiter.api.Test
    public void testNullCaller() throws Exception {
        Assertions.assertThrows(NullPointerException.class, () -> {
            MethodHandles.privateLookupIn(getClass(), null);
        });
    }
}
