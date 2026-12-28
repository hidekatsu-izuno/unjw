/*
 * Copyright (c) 2013, 2020, Oracle and/or its affiliates. All rights reserved.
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
/**
 * @test
 * @bug 5015163 7172553 8249258
 * @summary tests StringJoinerTest
 * @modules java.base/jdk.internal.util
 * @requires vm.bits == "64" & os.maxMemory > 4G
 * @run testng/othervm -Xmx4g -XX:+CompactStrings StringJoinerTest
 * @author Jim Gish
 */
import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.util.ArrayList;
import java.util.StringJoiner;

import static jdk.internal.util.ArraysSupport.SOFT_MAX_ARRAY_LENGTH;



public class StringJoinerTest {

    private static final String EMPTY = "EMPTY";
    private static final String ONE = "One";
    private static final int ONE_LEN = ONE.length();
    private static final String TWO = "Two";
    private static final int TWO_LEN = TWO.length();
    private static final String THREE = "Three";
    private static final String FOUR = "Four";
    private static final String FIVE = "Five";
    private static final String DASH = "-";
    private static final String MAX_STRING = "*".repeat(SOFT_MAX_ARRAY_LENGTH);

    @org.junit.jupiter.api.Test
    public void addAddAll() {
        StringJoiner sj = new StringJoiner(DASH, "{", "}");
        sj.add(ONE);

        ArrayList<String> nextOne = new ArrayList<>();
        nextOne.add(TWO);
        nextOne.add(THREE);
        nextOne.stream().forEachOrdered(sj::add);

        String expected = "{"+ONE+DASH+TWO+DASH+THREE+"}";
        ValueAssertions.assertValueEquals(sj.toString(), expected);
    }

    void addAlladd() {
        StringJoiner sj = new StringJoiner(DASH, "{", "}");

        ArrayList<String> firstOne = new ArrayList<>();
        firstOne.add(ONE);
        firstOne.add(TWO);
        firstOne.stream().forEachOrdered(sj::add);

        sj.add(THREE);

        String expected = "{"+ONE+DASH+TWO+DASH+THREE+"}";
        ValueAssertions.assertValueEquals(sj.toString(), expected);
    }

    // The following tests do two successive adds of different types
    @org.junit.jupiter.api.Test
    public void addAlladdAll() {
        StringJoiner sj = new StringJoiner(DASH, "{", "}");
        ArrayList<String> firstOne = new ArrayList<>();
        firstOne.add(ONE);
        firstOne.add(TWO);
        firstOne.add(THREE);
        firstOne.stream().forEachOrdered(sj::add);

        ArrayList<String> nextOne = new ArrayList<>();
        nextOne.add(FOUR);
        nextOne.add(FIVE);
        nextOne.stream().forEachOrdered(sj::add);

        String expected = "{"+ONE+DASH+TWO+DASH+THREE+DASH+FOUR+DASH+FIVE+"}";
        ValueAssertions.assertValueEquals(sj.toString(), expected);
    }

    @org.junit.jupiter.api.Test
    public void addCharSequence() {
        StringJoiner sj = new StringJoiner(",");
        CharSequence cs_one = ONE;
        CharSequence cs_two = TWO;

        sj.add(cs_one);
        sj.add(cs_two);

        ValueAssertions.assertValueEquals(sj.toString(), ONE + "," + TWO);

        sj = new StringJoiner(DASH, "{", "}");
        sj.add(cs_one);
        sj.add(cs_two);

        ValueAssertions.assertValueEquals(sj.toString(), "{" + ONE + DASH + TWO + "}");

        StringBuilder builder = new StringBuilder(ONE);
        StringBuffer buffer = new StringBuffer(THREE);
        sj = new StringJoiner(", ", "{ ", " }");
        sj.add(builder).add(buffer);
        builder.append(TWO);
        buffer.append(FOUR);
        ValueAssertions.assertValueEquals(sj.toString(), "{ " + ONE + ", " + THREE + " }",
                "CharSequence is copied when add");
        sj.add(builder);
        ValueAssertions.assertValueEquals(sj.toString(), "{ " + ONE + ", " + THREE + ", " + ONE +
                TWO + " }");
    }

    @org.junit.jupiter.api.Test
    public void addCharSequenceWithEmptyValue() {
        StringJoiner sj = new StringJoiner(",").setEmptyValue(EMPTY);
        CharSequence cs_one = ONE;
        CharSequence cs_two = TWO;

        sj.add(cs_one);
        sj.add(cs_two);

        ValueAssertions.assertValueEquals(sj.toString(), ONE + "," + TWO);

        sj = new StringJoiner(DASH, "{", "}");
        sj.add(cs_one);
        sj.add(cs_two);
        ValueAssertions.assertValueEquals(sj.toString(), "{" + ONE + DASH + TWO + "}");

        sj = new StringJoiner(DASH, "{", "}");
        ValueAssertions.assertValueEquals(sj.toString(), "{}");

        sj = new StringJoiner("=", "{", "}").setEmptyValue("");
        ValueAssertions.assertValueEquals(sj.toString(), "");

        sj = new StringJoiner(DASH, "{", "}").setEmptyValue(EMPTY);
        ValueAssertions.assertValueEquals(sj.toString(), EMPTY);

        sj.add(cs_one);
        sj.add(cs_two);
        ValueAssertions.assertValueEquals(sj.toString(), "{" + ONE + DASH + TWO + "}");
    }

    @org.junit.jupiter.api.Test
    public void addString() {
        StringJoiner sj = new StringJoiner(DASH);
        sj.add(ONE);
        ValueAssertions.assertValueEquals(sj.toString(), ONE);

        sj = new StringJoiner(DASH, "{", "}");
        sj.add(ONE);
        ValueAssertions.assertValueEquals(sj.toString(), "{" + ONE + "}");

        sj.add(TWO);
        ValueAssertions.assertValueEquals(sj.toString(), "{" + ONE + DASH + TWO + "}");
    }

    @org.junit.jupiter.api.Test
    public void lengthWithCustomEmptyValue() {
        StringJoiner sj = new StringJoiner(DASH, "<", ">").setEmptyValue(EMPTY);
        ValueAssertions.assertValueEquals(sj.length(), EMPTY.length());
        sj.add("");
        ValueAssertions.assertValueEquals(sj.length(), "<>".length());
        sj.add("");
        ValueAssertions.assertValueEquals(sj.length(), "<->".length());
        sj.add(ONE);
        ValueAssertions.assertValueEquals(sj.length(), 4 + ONE_LEN);
        ValueAssertions.assertValueEquals(sj.toString().length(), sj.length());
        sj.add(TWO);
        ValueAssertions.assertValueEquals(sj.length(), 5 + ONE_LEN + TWO_LEN);
        ValueAssertions.assertValueEquals(sj.toString().length(), sj.length());
        sj = new StringJoiner("||", "<", "-->");
        ValueAssertions.assertValueEquals(sj.length(), 4);
        ValueAssertions.assertValueEquals(sj.toString().length(), sj.length());
        sj.add("abcdef");
        ValueAssertions.assertValueEquals(sj.length(), 10);
        ValueAssertions.assertValueEquals(sj.toString().length(), sj.length());
        sj.add("xyz");
        ValueAssertions.assertValueEquals(sj.length(), 15);
        ValueAssertions.assertValueEquals(sj.toString().length(), sj.length());
    }

    @org.junit.jupiter.api.Test
    public void noAddAndEmptyValue() {
        StringJoiner sj = new StringJoiner(DASH, "", "").setEmptyValue(EMPTY);
        ValueAssertions.assertValueEquals(sj.toString(), EMPTY);

        sj = new StringJoiner(DASH, "<..", "");
        ValueAssertions.assertValueEquals(sj.toString(), "<..");

        sj = new StringJoiner(DASH, "<..", "");
        ValueAssertions.assertValueEquals(sj.toString(), "<..");

        sj = new StringJoiner(DASH, "", "==>");
        ValueAssertions.assertValueEquals(sj.toString(), "==>");

        sj = new StringJoiner(DASH, "{", "}");
        ValueAssertions.assertValueEquals(sj.toString(), "{}");
    }

    @org.junit.jupiter.api.Test
    public void setEmptyValueNull() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            new StringJoiner(DASH, "{", "}").setEmptyValue(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void setDelimiterNull() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            new StringJoiner(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void setPrefixNull() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            new StringJoiner(DASH, null, "}");
        });
    }

    @org.junit.jupiter.api.Test
    public void setSuffixNull() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            new StringJoiner(DASH, "{", null);
        });
    }

    @org.junit.jupiter.api.Test
    public void stringFromtoString() {
        StringJoiner sj = new StringJoiner(", ");
        ValueAssertions.assertValueEquals(sj.toString(), "");
        sj = new StringJoiner(",", "{", "}");
        ValueAssertions.assertValueEquals(sj.toString(), "{}");

        sj = new StringJoiner(",");
        sj.add(ONE);
        ValueAssertions.assertValueEquals(sj.toString(), ONE);

        sj.add(TWO);
        ValueAssertions.assertValueEquals(sj.toString(), ONE + "," + TWO);

        sj = new StringJoiner(",", "{--", "--}");
        sj.add(ONE);
        sj.add(TWO);
        ValueAssertions.assertValueEquals(sj.toString(), "{--" + ONE + "," + TWO + "--}");

    }

    @org.junit.jupiter.api.Test
    public void stringFromtoStringWithEmptyValue() {
        StringJoiner sj = new StringJoiner(" ", "", "");
        ValueAssertions.assertValueEquals(sj.toString(), "");
        sj = new StringJoiner(", ");
        ValueAssertions.assertValueEquals(sj.toString(), "");
        sj = new StringJoiner(",", "{", "}");
        ValueAssertions.assertValueEquals(sj.toString(), "{}");

        sj = new StringJoiner(",", "{", "}").setEmptyValue("");
        ValueAssertions.assertValueEquals(sj.toString(), "");

        sj = new StringJoiner(",");
        sj.add(ONE);
        ValueAssertions.assertValueEquals(sj.toString(), ONE);

        sj.add(TWO);
        ValueAssertions.assertValueEquals(sj.toString(), ONE + "," + TWO);

        sj = new StringJoiner(",", "{--", "--}");
        sj.add(ONE);
        ValueAssertions.assertValueEquals(sj.toString(), "{--" + ONE + "--}" );

        sj.add(TWO);
        ValueAssertions.assertValueEquals(sj.toString(), "{--" + ONE + "," + TWO + "--}");

    }

    @org.junit.jupiter.api.Test
    public void toStringWithCustomEmptyValue() {
        StringJoiner sj = new StringJoiner(DASH, "<", ">").setEmptyValue(EMPTY);
        ValueAssertions.assertValueEquals(sj.toString(), EMPTY);
        sj.add("");
        ValueAssertions.assertValueEquals(sj.toString(), "<>");
        sj.add("");
        ValueAssertions.assertValueEquals(sj.toString(), "<->");
    }

    private void testCombos(String infix, String prefix, String suffix) {
        StringJoiner sj = new StringJoiner(infix, prefix, suffix);
        ValueAssertions.assertValueEquals(sj.toString(), prefix + suffix);
        ValueAssertions.assertValueEquals(sj.toString().length(), sj.length());
        // EmptyValue
        sj = new StringJoiner(infix, prefix, suffix).setEmptyValue("<NONE>");
        ValueAssertions.assertValueEquals(sj.toString(), "<NONE>");
        ValueAssertions.assertValueEquals(sj.toString().length(), sj.length());

        // empty in front
        sj.add("");
        ValueAssertions.assertValueEquals(sj.toString(), prefix + suffix);
        // empty in middle
        sj.add("");
        ValueAssertions.assertValueEquals(sj.toString(), prefix + infix + suffix);
        sj.add("1");
        ValueAssertions.assertValueEquals(sj.toString(), prefix + infix + infix + "1" + suffix);
        // empty at end
        sj.add("");
        ValueAssertions.assertValueEquals(sj.toString(), prefix + infix + infix + "1" + infix + suffix);

        sj = new StringJoiner(infix, prefix, suffix).setEmptyValue("<NONE>");
        sj.add("1");
        ValueAssertions.assertValueEquals(sj.toString(), prefix + "1" + suffix);
        sj.add("2");
        ValueAssertions.assertValueEquals(sj.toString(), prefix + "1" + infix + "2" + suffix);
        sj.add("");
        ValueAssertions.assertValueEquals(sj.toString(), prefix + "1" + infix + "2" + infix + suffix);
        sj.add("3");
        ValueAssertions.assertValueEquals(sj.toString(), prefix + "1" + infix + "2" + infix + infix + "3" + suffix);
    }

    @org.junit.jupiter.api.Test
    public void testDelimiterCombinations() {
        testCombos("", "", "");
        testCombos("", "<", "");
        testCombos("", "", ">");
        testCombos("", "<", ">");
        testCombos(",", "", "");
        testCombos(",", "<", "");
        testCombos(",", "", ">");
        testCombos(",", "<", ">");
    }

    @org.junit.jupiter.api.Test
    public void OOM1() {
        try {
            new StringJoiner(MAX_STRING, MAX_STRING, MAX_STRING).toString();
            Assertions.fail("Should have thrown OutOfMemoryError");
        } catch (OutOfMemoryError ex) {
            // okay
        }
    }

    @org.junit.jupiter.api.Test
    public void OOM2() {
        try {
            new StringJoiner(MAX_STRING, MAX_STRING, "").toString();
            Assertions.fail("Should have thrown OutOfMemoryError");
        } catch (OutOfMemoryError ex) {
            // okay
        }
    }

    @org.junit.jupiter.api.Test
    public void OOM3() {
        try {
            new StringJoiner(MAX_STRING, "", MAX_STRING).toString();
            Assertions.fail("Should have thrown OutOfMemoryError");
        } catch (OutOfMemoryError ex) {
            // okay
        }
    }

    @org.junit.jupiter.api.Test
    public void OOM4() {
        try {
            new StringJoiner("", MAX_STRING, MAX_STRING).toString();
            Assertions.fail("Should have thrown OutOfMemoryError");
        } catch (OutOfMemoryError ex) {
            // okay
        }
    }
}

