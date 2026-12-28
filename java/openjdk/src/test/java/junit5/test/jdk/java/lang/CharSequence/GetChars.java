/*
 * Copyright (c) 2025, Oracle and/or its affiliates. All rights reserved.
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
 * @bug 8343110
 * @summary Check for expected behavior of default implementation of
 *          CharSequence.getChars().
 * @run testng GetChars
 */
public class GetChars {
    private static CharSequence CS = new CharSequence() {
        @Override
        public int length() {
            return 4;
        }

        @Override
        public char charAt(int index) {
            return "Test".charAt(index);
        }

        @Override
        public CharSequence subSequence(int start, int end) {
            throw new UnsupportedOperationException();
        }
    };

    @org.junit.jupiter.api.Test
    public void testExactCopy() {
        var dst = new char[4];
        CS.getChars(0, 4, dst, 0);
        openjdk.ValueAssertions.assertValueEquals(dst, new char[] {'T', 'e', 's', 't'});
    }

    @org.junit.jupiter.api.Test
    public void testPartialCopy() {
        var dst = new char[2];
        CS.getChars(1, 3, dst, 0);
        openjdk.ValueAssertions.assertValueEquals(dst, new char[] {'e', 's'});
    }

    @org.junit.jupiter.api.Test
    public void testPositionedCopy() {
        var dst = new char[] {1, 2, 3, 4, 5, 6};
        CS.getChars(0, 4, dst, 1);
        openjdk.ValueAssertions.assertValueEquals(dst, new char[] {1, 'T', 'e', 's', 't', 6});
    }

    @org.junit.jupiter.api.Test
    public void testSrcBeginIsNegative() {
        org.junit.jupiter.api.Assertions.assertThrows(IndexOutOfBoundsException.class,
                () -> CS.getChars(-1, 3, new char[4], 0));
    }

    @org.junit.jupiter.api.Test
    public void testDstBeginIsNegative() {
        org.junit.jupiter.api.Assertions.assertThrows(IndexOutOfBoundsException.class,
                () -> CS.getChars(0, 4, new char[4], -1));
    }

    @org.junit.jupiter.api.Test
    public void testSrcBeginIsGreaterThanSrcEnd() {
        org.junit.jupiter.api.Assertions.assertThrows(IndexOutOfBoundsException.class,
                () -> CS.getChars(4, 0, new char[4], 0));
    }

    @org.junit.jupiter.api.Test
    public void testSrcEndIsGreaterThanSequenceLength() {
        org.junit.jupiter.api.Assertions.assertThrows(IndexOutOfBoundsException.class,
                () -> CS.getChars(0, 5, new char[4], 0));
    }

    @org.junit.jupiter.api.Test
    public void testRequestedLengthIsGreaterThanDstLength() {
        org.junit.jupiter.api.Assertions.assertThrows(IndexOutOfBoundsException.class,
                () -> CS.getChars(0, 4, new char[3], 0));
    }

    @org.junit.jupiter.api.Test
    public void testDstIsNull() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class,
                () -> CS.getChars(0, 4, null, 0));
    }

}
