/*
 * Copyright (c) 2015, 2017, Oracle and/or its affiliates. All rights reserved.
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
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Iterator;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.stream.Collectors;
import static org.testng.Assert.assertEquals;




import static org.testng.Assert.assertFalse;
import static org.testng.Assert.assertNotEquals;
import static org.testng.Assert.assertNotSame;
import static org.testng.Assert.assertSame;
import static org.testng.Assert.assertTrue;
import static org.testng.Assert.fail;

/*
 * @test
 * @bug 8048330
 * @summary Test convenience static factory methods on Set.
 * @run testng SetFactories
 */


@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class SetFactories {

    static final int NUM_STRINGS = 20; // should be larger than the largest fixed-arg overload
    static final String[] stringArray;
    static {
        String[] sa = new String[NUM_STRINGS];
        for (int i = 0; i < NUM_STRINGS; i++) {
            sa[i] = String.valueOf((char)('a' + i));
        }
        stringArray = sa;
    }

    static Object[] a(Set<String> act, Set<String> exp) {
        return new Object[] { act, exp };
    }

    static Set<String> hashSetOf(String... args) {
        return new HashSet<>(Arrays.asList(args));
    }

    
    public Iterator<Object[]> empty() {
        return Collections.singletonList(
            // actual, expected
            a(Set.of(), Collections.emptySet())
        ).iterator();
    }

    
    public Iterator<Object[]> nonempty() {
        return Arrays.asList(
            // actual, expected
            a(   Set.of("a"),
              hashSetOf("a")),
            a(   Set.of("a", "b"),
              hashSetOf("a", "b")),
            a(   Set.of("a", "b", "c"),
              hashSetOf("a", "b", "c")),
            a(   Set.of("a", "b", "c", "d"),
              hashSetOf("a", "b", "c", "d")),
            a(   Set.of("a", "b", "c", "d", "e"),
              hashSetOf("a", "b", "c", "d", "e")),
            a(   Set.of("a", "b", "c", "d", "e", "f"),
              hashSetOf("a", "b", "c", "d", "e", "f")),
            a(   Set.of("a", "b", "c", "d", "e", "f", "g"),
              hashSetOf("a", "b", "c", "d", "e", "f", "g")),
            a(   Set.of("a", "b", "c", "d", "e", "f", "g", "h"),
              hashSetOf("a", "b", "c", "d", "e", "f", "g", "h")),
            a(   Set.of("a", "b", "c", "d", "e", "f", "g", "h", "i"),
              hashSetOf("a", "b", "c", "d", "e", "f", "g", "h", "i")),
            a(   Set.of("a", "b", "c", "d", "e", "f", "g", "h", "i", "j"),
              hashSetOf("a", "b", "c", "d", "e", "f", "g", "h", "i", "j")),
            a(   Set.of("a", "b", "c", "d", "e", "f", "g", "h", "i", "j"),
                 Set.of("j", "i", "h", "g", "f", "e", "d", "c", "b", "a")),
            a(   Set.of(stringArray),
              hashSetOf(stringArray))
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
    public void cannotAdd(Set<String> act, Set<String> exp) {
        org.junit.jupiter.api.Assertions.assertThrows(UnsupportedOperationException.class, () -> {
            act.add("x");
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("nonempty")
    public void cannotRemove(Set<String> act, Set<String> exp) {
        org.junit.jupiter.api.Assertions.assertThrows(UnsupportedOperationException.class, () -> {
            act.remove(act.iterator().next());
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void contentsMatch(Set<String> act, Set<String> exp) {
        assertEquals(act, exp);
    }

    @org.junit.jupiter.api.Test
    public void dupsDisallowed2() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Set<String> set = Set.of("a", "a");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupsDisallowed3() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Set<String> set = Set.of("a", "b", "a");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupsDisallowed4() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Set<String> set = Set.of("a", "b", "c", "a");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupsDisallowed5() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Set<String> set = Set.of("a", "b", "c", "d", "a");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupsDisallowed6() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Set<String> set = Set.of("a", "b", "c", "d", "e", "a");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupsDisallowed7() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Set<String> set = Set.of("a", "b", "c", "d", "e", "f", "a");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupsDisallowed8() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Set<String> set = Set.of("a", "b", "c", "d", "e", "f", "g", "a");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupsDisallowed9() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Set<String> set = Set.of("a", "b", "c", "d", "e", "f", "g", "h", "a");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupsDisallowed10() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Set<String> set = Set.of("a", "b", "c", "d", "e", "f", "g", "h", "i", "a");
        });
    }

    @org.junit.jupiter.api.Test
    public void dupsDisallowedN() {
        org.junit.jupiter.api.Assertions.assertThrows(IllegalArgumentException.class, () -> {
            String[] array = stringArray.clone();
            array[0] = array[1];
            Set<String> set = Set.of(array);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void hashCodeEqual(Set<String> act, Set<String> exp) {
        assertEquals(act.hashCode(), exp.hashCode());
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void containsAll(Set<String> act, Set<String> exp) {
        assertTrue(act.containsAll(exp));
        assertTrue(exp.containsAll(act));
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowed1() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of((String)null); // force one-arg overload
        });
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowed2a() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of("a", null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowed2b() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of(null, "b");
        });
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowed3() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of("a", "b", null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowed4() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of("a", "b", "c", null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowed5() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of("a", "b", "c", "d", null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowed6() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of("a", "b", "c", "d", "e", null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowed7() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of("a", "b", "c", "d", "e", "f", null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowed8() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of("a", "b", "c", "d", "e", "f", "g", null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowed9() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of("a", "b", "c", "d", "e", "f", "g", "h", null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowed10() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of("a", "b", "c", "d", "e", "f", "g", "h", "i", null);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullDisallowedN() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            String[] array = stringArray.clone();
            array[0] = null;
            Set.of(array);
        });
    }

    @org.junit.jupiter.api.Test
    public void nullArrayDisallowed() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set.of((Object[])null);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void containsNullShouldThrowNPE(Set<String> act, Set<String> exp) {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            act.contains(null);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("all")
    public void serialEquality(Set<String> act, Set<String> exp) {
        // assume that act.equals(exp) tested elsewhere
        Set<String> copy = serialClone(act);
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

    Set<Integer> genSet() {
        return new HashSet<>(Arrays.asList(1, 2, 3));
    }

    @org.junit.jupiter.api.Test
    public void copyOfResultsEqual() {
        Set<Integer> orig = genSet();
        Set<Integer> copy = Set.copyOf(orig);

        assertEquals(orig, copy);
        assertEquals(copy, orig);
    }

    @org.junit.jupiter.api.Test
    public void copyOfModifiedUnequal() {
        Set<Integer> orig = genSet();
        Set<Integer> copy = Set.copyOf(orig);
        orig.add(4);

        assertNotEquals(orig, copy);
        assertNotEquals(copy, orig);
    }

    @org.junit.jupiter.api.Test
    public void copyOfIdentity() {
        Set<Integer> orig = genSet();
        Set<Integer> copy1 = Set.copyOf(orig);
        Set<Integer> copy2 = Set.copyOf(copy1);

        assertNotSame(orig, copy1);
        assertSame(copy1, copy2);
    }

    @org.junit.jupiter.api.Test
    public void copyOfRejectsNullCollection() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set<Integer> set = Set.copyOf(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void copyOfRejectsNullElements() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            Set<Integer> set = Set.copyOf(Arrays.asList(1, null, 3));
        });
    }

    @org.junit.jupiter.api.Test
    public void copyOfAcceptsDuplicates() {
        Set<Integer> set = Set.copyOf(Arrays.asList(1, 1, 2, 3, 3, 3));
        assertEquals(set, Set.of(1, 2, 3));
    }
}
