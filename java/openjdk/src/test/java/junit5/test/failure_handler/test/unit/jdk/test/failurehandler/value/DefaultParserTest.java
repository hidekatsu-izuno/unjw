/*
 * Copyright (c) 2015, Oracle and/or its affiliates. All rights reserved.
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

package jdk.test.failurehandler.value;



public class DefaultParserTest {
    @org.junit.jupiter.api.Test
    public void testParseStringArray() throws Exception {
        DefaultParser parser = new DefaultParser();
        String line = "a aa   aaa";
        String[] result = {"a", "aa", "", "", "aaa"};
        org.junit.jupiter.api.Assertions.assertArrayEquals(result,
                (Object[]) parser.parse(result.getClass(), line, " "));

        line = null;
        result = new String[]{};
        org.junit.jupiter.api.Assertions.assertArrayEquals(result,
                (Object[]) parser.parse(result.getClass(), line, " "));
    }

    @org.junit.jupiter.api.Test
    public void testParseObjectArray() throws Exception {
        DefaultParser parser = new DefaultParser();
        String line = "a aa   aaa";
        String[] result = {"a", "aa", "", "", "aaa"};
        org.junit.jupiter.api.Assertions.assertArrayEquals(result,
                (String[]) parser.parse(result.getClass(), line, " "));
        Object[] result2 = {"a", "aa", "", "", "aaa"};
        org.junit.jupiter.api.Assertions.assertArrayEquals(result2,
                (Object[]) parser.parse(result.getClass(), line, " "));
    }

    @org.junit.jupiter.api.Test
    public void testParseCharArray() throws Exception {
        DefaultParser parser = new DefaultParser();
        String line = "a b c a";
        char[] result = {'a', 'b', 'c', 'a'};
        org.junit.jupiter.api.Assertions.assertArrayEquals(result,
                (char[]) parser.parse(result.getClass(), line, " "));

        Character[] result2 = {'a', 'b', 'c', 'a'};
        org.junit.jupiter.api.Assertions.assertArrayEquals(result2,
                (Character[]) parser.parse(result2.getClass(), line, " "));
    }

    @org.junit.jupiter.api.Test
    public void testParseBoolean() throws Exception {
        DefaultParser parser = new DefaultParser();
        String line = "a b c a";
        org.junit.jupiter.api.Assertions.assertEquals(false,
                (boolean) parser.parse(boolean.class, line, " "));
        org.junit.jupiter.api.Assertions.assertEquals(Boolean.FALSE,
                parser.parse(Boolean.class, line, " "));
        line = "trUe";
        org.junit.jupiter.api.Assertions.assertEquals(true,
                (boolean) parser.parse(boolean.class, line, " "));
        org.junit.jupiter.api.Assertions.assertEquals(Boolean.TRUE,
                parser.parse(Boolean.class, line, " "));
    }

    @org.junit.jupiter.api.Test
    public void testParseShort() throws Exception {
        DefaultParser parser = new DefaultParser();
        org.junit.jupiter.api.Assertions.assertSame((short) 10,
                parser.parse(short.class, "10", " "), "10");
        org.junit.jupiter.api.Assertions.assertSame((short) 8,
                parser.parse(short.class, "010", " "), "010");
        org.junit.jupiter.api.Assertions.assertSame((short) 16,
                parser.parse(short.class, "0x10", " "), "0x10");
    }

    @org.junit.jupiter.api.Test
    public void testParseByte() throws Exception {
        DefaultParser parser = new DefaultParser();
        org.junit.jupiter.api.Assertions.assertSame((byte) 11,
                parser.parse(byte.class, "11", " "), "11");
        org.junit.jupiter.api.Assertions.assertSame((byte) 9,
                parser.parse(byte.class, "011", " "), "011");
        org.junit.jupiter.api.Assertions.assertSame((byte) 17,
                parser.parse(byte.class, "0x11", " "), "0x11");
    }

    @org.junit.jupiter.api.Test
    public void testParseInt() throws Exception {
        DefaultParser parser = new DefaultParser();
        org.junit.jupiter.api.Assertions.assertEquals((int) 20,
                parser.parse(int.class, "20", " "), "20");
        org.junit.jupiter.api.Assertions.assertEquals((int) 16,
                parser.parse(int.class, "020", " "), "020");
        org.junit.jupiter.api.Assertions.assertEquals((int) 32,
                parser.parse(int.class, "0x20", " "), "0x20");
    }


}
