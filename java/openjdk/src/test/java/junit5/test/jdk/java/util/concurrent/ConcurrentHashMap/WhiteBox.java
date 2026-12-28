/*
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

/*
 * This file is available under and governed by the GNU General Public
 * License version 2 only, as published by the Free Software Foundation.
 * However, the following notice accompanied the original version of this
 * file:
 *
 * Written by Martin Buchholz with assistance from members of JCP
 * JSR-166 Expert Group and released to the public domain, as
 * explained at http://creativecommons.org/publicdomain/zero/1.0/
 */

/*
 * @test
 * @modules java.base/java.util.concurrent:open
 * @run testng WhiteBox
 * @summary White box tests of implementation details
 */



import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.lang.invoke.VarHandle;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ThreadLocalRandom;
import java.util.function.Supplier;


public class WhiteBox {
    final ThreadLocalRandom rnd = ThreadLocalRandom.current();
    final VarHandle TABLE, NEXTTABLE, SIZECTL;
    final MethodHandle TABLE_SIZE_FOR;

    WhiteBox() throws ReflectiveOperationException {
        Class<?> mClass = ConcurrentHashMap.class;
        String nodeClassName = mClass.getName() + "$Node";
        Class<?> nodeClass = Class.forName(nodeClassName);
        Class<?> nodeArrayClass = Class.forName("[L" + nodeClassName + ";");
        MethodHandles.Lookup lookup
            = MethodHandles.privateLookupIn(mClass, MethodHandles.lookup());
        TABLE = lookup.findVarHandle(mClass, "table", nodeArrayClass);
        NEXTTABLE = lookup.findVarHandle(mClass, "nextTable", nodeArrayClass);
        SIZECTL = lookup.findVarHandle(mClass, "sizeCtl", int.class);
        TABLE_SIZE_FOR = lookup.findStatic(
                mClass, "tableSizeFor",
                MethodType.methodType(int.class, int.class));
    }

    Object[] table(ConcurrentHashMap m) { return (Object[]) TABLE.getVolatile(m); }
    Object[] nextTable(ConcurrentHashMap m) { return (Object[]) NEXTTABLE.getVolatile(m); }
    int sizeCtl(ConcurrentHashMap m) { return (int) SIZECTL.getVolatile(m); }
    int tableSizeFor(int n) {
        try {
            return (int) TABLE_SIZE_FOR.invoke(n);
        } catch (Throwable t) { throw new AssertionError(t); }
    }

    List<Supplier<ConcurrentHashMap>> newConcurrentHashMapSuppliers(
        int initialCapacity) {
        return List.of(
            () -> new ConcurrentHashMap(initialCapacity),
            () -> new ConcurrentHashMap(initialCapacity, 0.75f),
            () -> new ConcurrentHashMap(initialCapacity, 0.75f, 1));
    }

    ConcurrentHashMap newConcurrentHashMap(int initialCapacity) {
        List<Supplier<ConcurrentHashMap>> suppliers
            = newConcurrentHashMapSuppliers(initialCapacity);
        return suppliers.get(rnd.nextInt(suppliers.size())).get();
    }

    @org.junit.jupiter.api.Test
    public void defaultConstructor() {
        ConcurrentHashMap m = new ConcurrentHashMap();
        Assertions.assertNull(table(m));
        ValueAssertions.assertValueEquals(sizeCtl(m), 0);
        assertResizeNotInProgress(m);
    }

    @org.junit.jupiter.api.Test
    public void shouldNotResizeWhenInitialCapacityProvided() {
        int initialCapacity = rnd.nextInt(1, 100);
        Object[] initialTable = null;
        ConcurrentHashMap m = newConcurrentHashMap(initialCapacity);

        // table is lazily initialized
        Assertions.assertNull(table(m));
        int expectedInitialTableLength = sizeCtl(m);

        assertInvariants(m);
        for (int i = 0; i < initialCapacity; i++) {
            m.put(i * 100 + rnd.nextInt(100), i);
            if (i == 0)
                initialTable = table(m);
            else
                Assertions.assertSame(table(m), initialTable);
            assertInvariants(m);
        }
        ValueAssertions.assertValueEquals(initialTable.length, expectedInitialTableLength);
    }

    @org.junit.jupiter.api.Test
    public void constructorsShouldGiveSameInitialCapacity() {
        int initialCapacity = rnd.nextInt(1, 256);
        long distinctTableLengths
            = newConcurrentHashMapSuppliers(initialCapacity).stream()
            .map(Supplier::get)
            .mapToInt(map -> { map.put(42, 42); return table(map).length; })
            .distinct()
            .count();
        ValueAssertions.assertValueEquals(1L, distinctTableLengths);
    }

    @org.junit.jupiter.api.Test
    public void testTableSizeFor() {
        ValueAssertions.assertValueEquals(1, tableSizeFor(0));
        ValueAssertions.assertValueEquals(1, tableSizeFor(1));
        ValueAssertions.assertValueEquals(2, tableSizeFor(2));
        ValueAssertions.assertValueEquals(4, tableSizeFor(3));
        ValueAssertions.assertValueEquals(16, tableSizeFor(15));
        ValueAssertions.assertValueEquals(16, tableSizeFor(16));
        ValueAssertions.assertValueEquals(32, tableSizeFor(17));
        int maxSize = 1 << 30;
        ValueAssertions.assertValueEquals(maxSize, tableSizeFor(maxSize - 1));
        ValueAssertions.assertValueEquals(maxSize, tableSizeFor(maxSize));
        ValueAssertions.assertValueEquals(maxSize, tableSizeFor(maxSize + 1));
        ValueAssertions.assertValueEquals(maxSize, tableSizeFor(Integer.MAX_VALUE));
    }

    byte[] serialBytes(Object o) {
        try {
            ByteArrayOutputStream bos = new ByteArrayOutputStream();
            ObjectOutputStream oos = new ObjectOutputStream(bos);
            oos.writeObject(o);
            oos.flush();
            oos.close();
            return bos.toByteArray();
        } catch (Exception fail) {
            throw new AssertionError(fail);
        }
    }

    @SuppressWarnings("unchecked")
    <T> T serialClone(T o) {
        try {
            ObjectInputStream ois = new ObjectInputStream
                (new ByteArrayInputStream(serialBytes(o)));
            T clone = (T) ois.readObject();
            Assertions.assertNotSame(o, clone);
            Assertions.assertSame(o.getClass(), clone.getClass());
            return clone;
        } catch (Exception fail) {
            throw new AssertionError(fail);
        }
    }

    @org.junit.jupiter.api.Test
    public void testSerialization() {
        assertInvariants(serialClone(new ConcurrentHashMap()));

        ConcurrentHashMap m = newConcurrentHashMap(rnd.nextInt(100));
        m.put(1, 1);
        ConcurrentHashMap clone = serialClone(m);
        assertInvariants(clone);
        Assertions.assertNotSame(table(m), table(clone));
        ValueAssertions.assertValueEquals(m, clone);
        assertResizeNotInProgress(m);
        assertResizeNotInProgress(clone);
    }

    /** Checks conditions which should always be true. */
    void assertInvariants(ConcurrentHashMap m) {
        if (!m.isEmpty())
            Assertions.assertNotNull(table(m));
    }

    void assertResizeNotInProgress(ConcurrentHashMap m) {
        Assertions.assertTrue(sizeCtl(m) >= 0);
        Assertions.assertNull(nextTable(m));
    }
}
