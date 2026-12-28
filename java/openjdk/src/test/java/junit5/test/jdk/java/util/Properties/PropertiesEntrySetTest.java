/*
 * Copyright (c) 2020, Oracle and/or its affiliates. All rights reserved.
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
 * @test
 * @bug        8245694
 * @summary    tests the entrySet() method of Properties class
 * @author     Yu Li
 * @run testng PropertiesEntrySetTest
 */



import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.util.Properties;


public class PropertiesEntrySetTest {

    @org.junit.jupiter.api.Test
    public void testEquals() {
        Properties a = new Properties();
        var aEntrySet = a.entrySet();
        Assertions.assertFalse(aEntrySet.equals(null));
        Assertions.assertTrue(aEntrySet.equals(aEntrySet));

        Properties b = new Properties();
        var bEntrySet = b.entrySet();
        Assertions.assertTrue(bEntrySet.equals(aEntrySet));
        Assertions.assertTrue(bEntrySet.hashCode() == aEntrySet.hashCode());

        a.setProperty("p1", "1");
        Assertions.assertFalse(bEntrySet.equals(aEntrySet));
        Assertions.assertFalse(bEntrySet.hashCode() == aEntrySet.hashCode());

        b.setProperty("p1", "1");
        Assertions.assertTrue(aEntrySet.equals(bEntrySet));
        Assertions.assertTrue(bEntrySet.hashCode() == aEntrySet.hashCode());

        Properties c = new Properties();
        c.setProperty("p1", "2");
        var cEntrySet = c.entrySet();
        Assertions.assertFalse(cEntrySet.equals(bEntrySet));
        Assertions.assertFalse(bEntrySet.hashCode() == cEntrySet.hashCode());
        Assertions.assertFalse(cEntrySet.equals(aEntrySet));
        Assertions.assertFalse(aEntrySet.hashCode() == cEntrySet.hashCode());

        a.setProperty("p2", "2");
        Properties d = new Properties();
        d.setProperty("p2", "2");
        d.setProperty("p1", "1");
        var dEntrySet = d.entrySet();
        Assertions.assertTrue(dEntrySet.equals(aEntrySet));
        Assertions.assertTrue(aEntrySet.hashCode() == dEntrySet.hashCode());

        a.remove("p1");
        Assertions.assertFalse(aEntrySet.equals(dEntrySet));
        Assertions.assertFalse(aEntrySet.hashCode() == dEntrySet.hashCode());

        d.remove("p1", "1");
        Assertions.assertTrue(dEntrySet.equals(aEntrySet));
        Assertions.assertTrue(aEntrySet.hashCode() == dEntrySet.hashCode());

        a.clear();
        Assertions.assertFalse(aEntrySet.equals(dEntrySet));
        Assertions.assertFalse(aEntrySet.hashCode() == dEntrySet.hashCode());
        Assertions.assertTrue(aEntrySet.isEmpty());

        d.clear();
        Assertions.assertTrue(dEntrySet.equals(aEntrySet));
        Assertions.assertTrue(aEntrySet.hashCode() == dEntrySet.hashCode());
        Assertions.assertTrue(dEntrySet.isEmpty());
    }

    @org.junit.jupiter.api.Test
    public void testToString() {
        Properties a = new Properties();
        var aEntrySet = a.entrySet();
        ValueAssertions.assertValueEquals(aEntrySet.toString(), "[]");

        a.setProperty("p1", "1");
        ValueAssertions.assertValueEquals(aEntrySet.toString(), "[p1=1]");

        a.setProperty("p2", "2");
        ValueAssertions.assertValueEquals(aEntrySet.size(), 2);
        Assertions.assertTrue(aEntrySet.toString().trim().startsWith("["));
        Assertions.assertTrue(aEntrySet.toString().contains("p1=1"));
        Assertions.assertTrue(aEntrySet.toString().contains("p2=2"));
        Assertions.assertTrue(aEntrySet.toString().trim().endsWith("]"));

        Properties b = new Properties();
        b.setProperty("p2", "2");
        b.setProperty("p1", "1");
        var bEntrySet = b.entrySet();
        ValueAssertions.assertValueEquals(bEntrySet.size(), 2);
        Assertions.assertTrue(bEntrySet.toString().trim().startsWith("["));
        Assertions.assertTrue(bEntrySet.toString().contains("p1=1"));
        Assertions.assertTrue(bEntrySet.toString().contains("p2=2"));
        Assertions.assertTrue(bEntrySet.toString().trim().endsWith("]"));

        b.setProperty("p0", "0");
        ValueAssertions.assertValueEquals(bEntrySet.size(), 3);
        Assertions.assertTrue(bEntrySet.toString().contains("p0=0"));

        b.remove("p1");
        ValueAssertions.assertValueEquals(bEntrySet.size(), 2);
        Assertions.assertFalse(bEntrySet.toString().contains("p1=1"));
        Assertions.assertTrue(bEntrySet.toString().trim().startsWith("["));
        Assertions.assertTrue(bEntrySet.toString().contains("p0=0"));
        Assertions.assertTrue(bEntrySet.toString().contains("p2=2"));
        Assertions.assertTrue(bEntrySet.toString().trim().endsWith("]"));

        b.remove("p0", "0");
        ValueAssertions.assertValueEquals(bEntrySet.size(), 1);
        Assertions.assertFalse(bEntrySet.toString().contains("p0=0"));
        Assertions.assertTrue(bEntrySet.toString().trim().startsWith("["));
        Assertions.assertTrue(bEntrySet.toString().contains("p2=2"));
        Assertions.assertTrue(bEntrySet.toString().trim().endsWith("]"));

        b.clear();
        Assertions.assertTrue(bEntrySet.isEmpty());
        Assertions.assertTrue(bEntrySet.toString().equals("[]"));
    }

    @org.junit.jupiter.api.Test
    public void testEntrySetWithoutException() {
        Properties a = new Properties();
        a.setProperty("p1", "1");
        a.setProperty("p2", "2");
        var aEntrySet = a.entrySet();
        ValueAssertions.assertValueEquals(aEntrySet.size(), 2);

        var i = aEntrySet.iterator();
        var e1 = i.next();
        i.remove();
        Assertions.assertFalse(aEntrySet.contains(e1));
        ValueAssertions.assertValueEquals(aEntrySet.size(), 1);

        var e2 = i.next();
        aEntrySet.remove(e2);
        Assertions.assertFalse(aEntrySet.contains(e2));
        Assertions.assertTrue(aEntrySet.isEmpty());

        a.setProperty("p1", "1");
        a.setProperty("p3", "3");
        Properties b = new Properties();
        b.setProperty("p2", "2");
        b.setProperty("p1", "1");
        var bEntrySet = b.entrySet();

        Assertions.assertFalse(bEntrySet.containsAll(aEntrySet));
        ValueAssertions.assertValueEquals(bEntrySet.size(), 2);

        Assertions.assertTrue(bEntrySet.removeAll(aEntrySet));
        ValueAssertions.assertValueEquals(bEntrySet.size(), 1);

        Assertions.assertTrue(bEntrySet.retainAll(aEntrySet));
        Assertions.assertTrue(bEntrySet.isEmpty());
        ValueAssertions.assertValueEquals(aEntrySet.size(), 2);

        aEntrySet.clear();
        Assertions.assertTrue(aEntrySet.isEmpty());
    }

    @org.junit.jupiter.api.Test
    public void testEntrySetExceptionWhenAdd() {
        Properties a = new Properties();
        a.setProperty("p1", "1");
        var aEntrySet = a.entrySet();

        Properties b = new Properties();
        b.setProperty("p2", "2");
        var bEntrySet = b.entrySet();

        Assertions.assertThrows(UnsupportedOperationException.class, () -> aEntrySet.addAll(bEntrySet));
        Assertions.assertThrows(UnsupportedOperationException.class, () -> aEntrySet.add(bEntrySet.iterator().next()));
    }
}
