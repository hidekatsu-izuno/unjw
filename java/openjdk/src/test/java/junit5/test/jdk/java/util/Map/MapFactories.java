/*
 * Copyright (c) 2015, 2021, Oracle and/or its affiliates. All rights reserved.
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

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.util.AbstractMap;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Iterator;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.stream.IntStream;




import static org.testng.Assert.assertEquals;
import static org.testng.Assert.assertFalse;
import static org.testng.Assert.assertNotEquals;
import static org.testng.Assert.assertNotSame;
import static org.testng.Assert.assertSame;
import static org.testng.Assert.assertThrows;
import static org.testng.Assert.assertTrue;

/*
 * @test
 * @bug 8048330 8221924
 * @summary Test convenience static factory methods on Map.
 * @run testng MapFactories
 */

@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class MapFactories {

    static final int MAX_ENTRIES = 20; // should be larger than the largest fixed-arg overload
    static String valueFor(int i) {
        // the String literal below should be of length MAX_ENTRIES
        return "abcdefghijklmnopqrst".substring(i, i+1);
    }

    // for "expected" values
    Map<Integer,String> genMap(int n) {
        Map<Integer,String> result = new HashMap<>();
        for (int i = 0; i < n; i++) {
            result.put(i, valueFor(i));
        }
        return result;
    }

    // for varargs Map.Entry methods

    @SuppressWarnings("unchecked")
    Map.Entry<Integer,String>[] genEmptyEntryArray1() {
        return (Map.Entry<Integer,String>[])new Map.Entry<?,?>[1];
    }

    @SuppressWarnings("unchecked")
    Map.Entry<Integer,String>[] genEntries(int n) {
        return IntStream.range(0, n)
            .mapToObj(i -> Map.entry(i, valueFor(i)))
            .toArray(Map.Entry[]::new);
    }

    // returns array of [actual, expected]
    static Object[] a(Map<Integer,String> act, Map<Integer,String> exp) {
        return new Object[] { act, exp };
    }

    
    public Iterator<Object[]> empty() {
        return Collections.singletonList(
            a(Map.of(), genMap(0))
        ).iterator();
    }

    
    @SuppressWarnings("unchecked")
    public Iterator<Object[]> nonempty() {
        return Arrays.asList(
            a(Map.of(0, "a"), genMap(1)),
            a(Map.of(0, "a", 1, "b"), genMap(2)),
            a(Map.of(0, "a", 1, "b", 2, "c"), genMap(3)),
            a(Map.of(0, "a", 1, "b", 2, "c", 3, "d"), genMap(4)),
            a(Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e"), genMap(5)),
            a(Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e", 5, "f"), genMap(6)),
            a(Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e", 5, "f", 6, "g"), genMap(7)),
            a(Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e", 5, "f", 6, "g", 7, "h"), genMap(8)),
            a(Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e", 5, "f", 6, "g", 7, "h", 8, "i"), genMap(9)),
            a(Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e", 5, "f", 6, "g", 7, "h", 8, "i", 9, "j"), genMap(10)),
            a(Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e", 5, "f", 6, "g", 7, "h", 8, "i", 9, "j"),
              Map.of(4, "e", 5, "f", 6, "g", 7, "h", 8, "i", 9, "j", 0, "a", 1, "b", 2, "c", 3, "d")),
            a(Map.ofEntries(genEntries(MAX_ENTRIES)), genMap(MAX_ENTRIES))
        ).iterator();
    }

    
    public Iterator<Object[]> all() {
        List<Object[]> all = new ArrayList<>();
        empty().forEachRemaining(all::add);
        nonempty().forEachRemaining(all::add);
        return all.iterator();
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void cannotPutNew(Map<Integer,String> act, Map<Integer,String> exp) {
        org.junit.jupiter.api.Assertions.assertThrows(UnsupportedOperationException.class, () -> {
            act.put(-1, "xyzzy");
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("nonempty")
    public void cannotPutOld(Map<Integer,String> act, Map<Integer,String> exp) {
        org.junit.jupiter.api.Assertions.assertThrows(UnsupportedOperationException.class, () -> {
            act.put(0, "a");
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("nonempty")
    public void cannotRemove(Map<Integer,String> act, Map<Integer,String> exp) {
        org.junit.jupiter.api.Assertions.assertThrows(UnsupportedOperationException.class, () -> {
            act.remove(act.keySet().iterator().next());
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void contentsMatch(Map<Integer,String> act, Map<Integer,String> exp) {
        assertEquals(act, exp);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void containsAllKeys(Map<Integer,String> act, Map<Integer,String> exp) {
        assertTrue(act.keySet().containsAll(exp.keySet()));
        assertTrue(exp.keySet().containsAll(act.keySet()));
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void containsAllValues(Map<Integer,String> act, Map<Integer,String> exp) {
        assertTrue(act.values().containsAll(exp.values()));
        assertTrue(exp.values().containsAll(act.values()));
    }

    @org.junit.jupiter.api.Test
    public void dupKeysDisallowed2() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 0, "b");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupKeysDisallowed3() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 0, "c");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupKeysDisallowed4() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 0, "d");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupKeysDisallowed5() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 0, "e");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupKeysDisallowed6() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              0, "f");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupKeysDisallowed7() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", 0, "g");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupKeysDisallowed8() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", 6, "g", 0, "h");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupKeysDisallowed9() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", 6, "g", 7, "h", 0, "i");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupKeysDisallowed10() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", 6, "g", 7, "h", 8, "i", 0, "j");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupKeysDisallowedN() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Map.Entry<Integer,String>[] entries = genEntries(MAX_ENTRIES);
            entries[MAX_ENTRIES-1] = Map.entry(0, "xxx");
            Map<Integer, String> map = Map.ofEntries(entries);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void hashCodeEquals(Map<Integer,String> act, Map<Integer,String> exp) {
        assertEquals(act.hashCode(), exp.hashCode());
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowed1() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(null, "a");
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowed1() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowed2() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", null, "b");
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowed2() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowed3() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", null, "c");
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowed3() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowed4() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", null, "d");
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowed4() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowed5() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", null, "e");
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowed5() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowed6() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              null, "f");
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowed6() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowed7() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", null, "g");
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowed7() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", 6, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowed8() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", 6, "g", null, "h");
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowed8() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", 6, "g", 7, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowed9() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", 6, "g", 7, "h", null, "i");
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowed9() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", 6, "g", 7, "h", 8, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowed10() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", 6, "g", 7, "h", 8, "i", null, "j");
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowed10() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.of(0, "a", 1, "b", 2, "c", 3, "d", 4, "e",
                                              5, "f", 6, "g", 7, "h", 8, "i", 9, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowedVar1() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map.Entry<Integer,String>[] entries = genEmptyEntryArray1();
            entries[0] = new AbstractMap.SimpleImmutableEntry<>(null, "a");
            Map<Integer, String> map = Map.ofEntries(entries);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowedVar1() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map.Entry<Integer,String>[] entries = genEmptyEntryArray1();
            entries[0] = new AbstractMap.SimpleImmutableEntry<>(0, null);
            Map<Integer, String> map = Map.ofEntries(entries);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullEntryDisallowedVar1() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map.Entry<Integer,String>[] entries = genEmptyEntryArray1();
            Map<Integer, String> map = Map.ofEntries(entries);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullKeyDisallowedVarN() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map.Entry<Integer,String>[] entries = genEntries(MAX_ENTRIES);
            entries[0] = new AbstractMap.SimpleImmutableEntry<>(null, "a");
            Map<Integer, String> map = Map.ofEntries(entries);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullValueDisallowedVarN() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map.Entry<Integer,String>[] entries = genEntries(MAX_ENTRIES);
            entries[0] = new AbstractMap.SimpleImmutableEntry<>(0, null);
            Map<Integer, String> map = Map.ofEntries(entries);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullEntryDisallowedVarN() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map.Entry<Integer,String>[] entries = genEntries(MAX_ENTRIES);
            entries[5] = null;
            Map<Integer, String> map = Map.ofEntries(entries);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullArrayDisallowed() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map.ofEntries((Map.Entry<?,?>[])null);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void containsValueNullShouldThrowNPE(Map<Integer,String> act, Map<Integer,String> exp) {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            act.containsValue(null);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void containsKeyNullShouldThrowNPE(Map<Integer,String> act, Map<Integer,String> exp) {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            act.containsKey(null);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void getNullShouldThrowNPE(Map<Integer,String> act, Map<Integer,String> exp) {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            act.get(null);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void serialEquality(Map<Integer, String> act, Map<Integer, String> exp) {
        // assume that act.equals(exp) tested elsewhere
        Map<Integer, String> copy = serialClone(act);
        assertEquals(act, copy);
        assertEquals(copy, exp);
    }

    @SuppressWarnings("unchecked")
    static <T> T serialClone(T obj) {
        try {
            ByteArrayOutputStream baos = new ByteArrayOutputStream();
            try (ObjectOutputStream oos = new ObjectOutputStream(baos)) {
                oos.writeObject(obj);
            }
            ByteArrayInputStream bais = new ByteArrayInputStream(baos.toByteArray());
            ObjectInputStream ois = new ObjectInputStream(bais);
            return (T) ois.readObject();
        } catch (IOException | ClassNotFoundException e) {
            throw new AssertionError(e);
        }
    }

    Map<Integer, String> genMap() {
        Map<Integer, String> map = new HashMap<>();
        map.put(1, "a");
        map.put(2, "b");
        map.put(3, "c");
        return map;
    }

    @org.junit.jupiter.api.Test
    public void copyOfResultsEqual() {
        Map<Integer, String> orig = genMap();
        Map<Integer, String> copy = Map.copyOf(orig);

        assertEquals(orig, copy);
        assertEquals(copy, orig);
    }

    @org.junit.jupiter.api.Test
    public void copyOfModifiedUnequal() {
        Map<Integer, String> orig = genMap();
        Map<Integer, String> copy = Map.copyOf(orig);
        orig.put(4, "d");

        assertNotEquals(orig, copy);
        assertNotEquals(copy, orig);
    }

    @org.junit.jupiter.api.Test
    public void copyOfIdentity() {
        Map<Integer, String> orig = genMap();
        Map<Integer, String> copy1 = Map.copyOf(orig);
        Map<Integer, String> copy2 = Map.copyOf(copy1);

        assertNotSame(orig, copy1);
        assertSame(copy1, copy2);
    }

    @org.junit.jupiter.api.Test
    public void copyOfRejectsNullMap() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = Map.copyOf(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void copyOfRejectsNullKey() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = genMap();
            map.put(null, "x");
            Map<Integer, String> copy = Map.copyOf(map);
        });
    }

    @org.junit.jupiter.api.Test
    public void copyOfRejectsNullValue() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map<Integer, String> map = genMap();
            map.put(-1, null);
            Map<Integer, String> copy = Map.copyOf(map);
        });
    }

    // Map::entry tests

    @org.junit.jupiter.api.Test
    public void entryWithNullKeyDisallowed() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map.Entry<Integer,String> e = Map.entry(null, "x");
        });
    }

    @org.junit.jupiter.api.Test
    public void entryWithNullValueDisallowed() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map.Entry<Integer,String> e = Map.entry(0, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void entrySetValueDisallowed() {
        var e = Map.entry("a", "b");
        assertThrows(UnsupportedOperationException.class, () -> e.setValue("x"));
    }

    @org.junit.jupiter.api.Test
    public void entryBasicTests() {
        Map.Entry<String,String> kvh1 = Map.entry("xyzzy", "plugh");
        Map.Entry<String,String> kvh2 = Map.entry("foobar", "blurfl");
        Map.Entry<String,String> sie = new AbstractMap.SimpleImmutableEntry<>("xyzzy", "plugh");

        assertTrue(kvh1.equals(sie));
        assertTrue(sie.equals(kvh1));
        assertFalse(kvh2.equals(sie));
        assertFalse(sie.equals(kvh2));
        assertEquals(kvh1.hashCode(), sie.hashCode());
        assertEquals(kvh1.toString(), sie.toString());
    }

    // Map.Entry::copyOf tests

    @org.junit.jupiter.api.Test
    public void entryCopyNullDisallowed() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Map.Entry.copyOf(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void entryCopyWithNullKeyDisallowed() {
        var e = new AbstractMap.SimpleEntry<>(null, "b");
        assertThrows(NullPointerException.class, () -> Map.Entry.copyOf(e));
    }

    @org.junit.jupiter.api.Test
    public void entryCopyWithNullValueDisallowed() {
        var e = new AbstractMap.SimpleEntry<>("a", null);
        assertThrows(NullPointerException.class, () -> Map.Entry.copyOf(e));
    }

    @org.junit.jupiter.api.Test
    public void entryCopySetValueDisallowed() {
        var e = new AbstractMap.SimpleEntry<>("a", "b");
        var c = Map.Entry.copyOf(e);
        assertThrows(UnsupportedOperationException.class, () -> c.setValue("x"));
    }

    @org.junit.jupiter.api.Test
    public void entryCopyBasicTests() {
        Map.Entry<String,String> orig = new AbstractMap.SimpleImmutableEntry<>("xyzzy", "plugh");
        Map.Entry<String,String> copy1 = Map.Entry.copyOf(orig);
        Map.Entry<String,String> copy2 = Map.Entry.copyOf(copy1);

        assertEquals(orig, copy1);
        assertEquals(copy1, orig);
        assertEquals(orig, copy2);
        assertEquals(copy2, orig);
        assertEquals(copy1, copy2);
        assertEquals(copy2, copy1);

        assertNotSame(orig, copy1);
        assertSame(copy1, copy2);

        assertEquals(copy1.hashCode(), orig.hashCode());
        assertEquals(copy1.toString(), orig.toString());
    }

    // compile-time test of wildcards
    @org.junit.jupiter.api.Test
    public void entryWildcardTests() {
        Map.Entry<Integer,Double> e1 = Map.entry(1, 2.0);
        Map.Entry<Float,Long> e2 = Map.entry(3.0f, 4L);
        Map<Number,Number> map = Map.ofEntries(e1, e2);
        assertEquals(map.size(), 2);
    }
}
