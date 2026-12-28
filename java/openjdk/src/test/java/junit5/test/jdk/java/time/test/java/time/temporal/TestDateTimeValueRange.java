/*
 * Copyright (c) 2012, 2020, Oracle and/or its affiliates. All rights reserved.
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
 * Copyright (c) 2009-2012, Stephen Colebourne & Michael Nascimento Santos
 *
 * All rights reserved.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions are met:
 *
 *  * Redistributions of source code must retain the above copyright notice,
 *    this list of conditions and the following disclaimer.
 *
 *  * Redistributions in binary form must reproduce the above copyright notice,
 *    this list of conditions and the following disclaimer in the documentation
 *    and/or other materials provided with the distribution.
 *
 *  * Neither the name of JSR-310 nor the names of its contributors
 *    may be used to endorse or promote products derived from this software
 *    without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
 * "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
 * LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
 * A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR
 * CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
 * EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
 * PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
 * PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
 * LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
 * NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
 * SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
 */
package test.java.time.temporal;


import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.time.DateTimeException;
import java.time.temporal.ChronoField;
import java.time.temporal.ValueRange;



import test.java.time.AbstractTest;

/**
 * Test.
 * @bug 8239520
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)

public class TestDateTimeValueRange extends AbstractTest {

    //-----------------------------------------------------------------------
    // Basics
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_immutable() {
        assertImmutable(ValueRange.class);
    }

    //-----------------------------------------------------------------------
    // of(long,long)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_of_longlong() {
        ValueRange test = ValueRange.of(1, 12);
        ValueAssertions.assertValueEquals(test.getMinimum(), 1);
        ValueAssertions.assertValueEquals(test.getLargestMinimum(), 1);
        ValueAssertions.assertValueEquals(test.getSmallestMaximum(), 12);
        ValueAssertions.assertValueEquals(test.getMaximum(), 12);
        ValueAssertions.assertValueEquals(test.isFixed(), true);
        ValueAssertions.assertValueEquals(test.isIntValue(), true);
    }

    @org.junit.jupiter.api.Test
    public void test_of_longlong_big() {
        ValueRange test = ValueRange.of(1, 123456789012345L);
        ValueAssertions.assertValueEquals(test.getMinimum(), 1);
        ValueAssertions.assertValueEquals(test.getLargestMinimum(), 1);
        ValueAssertions.assertValueEquals(test.getSmallestMaximum(), 123456789012345L);
        ValueAssertions.assertValueEquals(test.getMaximum(), 123456789012345L);
        ValueAssertions.assertValueEquals(test.isFixed(), true);
        ValueAssertions.assertValueEquals(test.isIntValue(), false);
    }

    @org.junit.jupiter.api.Test
    public void test_of_longlong_minGtMax() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ValueRange.of(12, 1);
        });
    }

    //-----------------------------------------------------------------------
    // of(long,long,long)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_of_longlonglong() {
        ValueRange test = ValueRange.of(1, 28, 31);
        ValueAssertions.assertValueEquals(test.getMinimum(), 1);
        ValueAssertions.assertValueEquals(test.getLargestMinimum(), 1);
        ValueAssertions.assertValueEquals(test.getSmallestMaximum(), 28);
        ValueAssertions.assertValueEquals(test.getMaximum(), 31);
        ValueAssertions.assertValueEquals(test.isFixed(), false);
        ValueAssertions.assertValueEquals(test.isIntValue(), true);
    }

    @org.junit.jupiter.api.Test
    public void test_of_longlonglong_minGtMax() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ValueRange.of(12, 1, 2);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_of_longlonglong_smallestmaxminGtMax() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ValueRange.of(1, 31, 28);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_of_longlonglong_minGtSmallestMax() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ValueRange.of(5, 2, 10);
        });
    }

    //-----------------------------------------------------------------------
    // of(long,long,long,long)
    //-----------------------------------------------------------------------
    
    Object[][] data_valid() {
        return new Object[][] {
                {1, 1, 1, 1},
                {1, 1, 1, 2},
                {1, 1, 2, 2},
                {1, 2, 3, 4},
                {1, 1, 28, 31},
                {1, 3, 31, 31},
                {-5, -4, -3, -2},
                {-5, -4, 3, 4},
                {1, 20, 10, 31},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_valid")
    public void test_of_longlonglonglong(long sMin, long lMin, long sMax, long lMax) {
        ValueRange test = ValueRange.of(sMin, lMin, sMax, lMax);
        ValueAssertions.assertValueEquals(test.getMinimum(), sMin);
        ValueAssertions.assertValueEquals(test.getLargestMinimum(), lMin);
        ValueAssertions.assertValueEquals(test.getSmallestMaximum(), sMax);
        ValueAssertions.assertValueEquals(test.getMaximum(), lMax);
        ValueAssertions.assertValueEquals(test.isFixed(), sMin == lMin && sMax == lMax);
        ValueAssertions.assertValueEquals(test.isIntValue(), true);
    }

    
    Object[][] data_invalid() {
        return new Object[][] {
                {1, 2, 31, 28},
                {1, 31, 2, 28},
                {31, 2, 1, 28},
                {31, 2, 3, 28},

                {2, 1, 28, 31},
                {2, 1, 31, 28},
                {12, 13, 1, 2},

                {10, 11, 0, 12}, // smallest minimum is greater than the smallest maximum
                {0, 1, 11, 10}, // smallest maximum is greater than the largest maximum
                {0, 11, 1, 10}, // largest minimum is greater than the largest maximum
                {1, 0, 10, 11}, // smallest minimum is greater than the largest minimum
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_invalid")
    public void test_of_longlonglonglong_invalid(long sMin, long lMin, long sMax, long lMax) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ValueRange.of(sMin, lMin, sMax, lMax);
        });
    }

    //-----------------------------------------------------------------------
    // isValidValue(long)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_isValidValue_long() {
        ValueRange test = ValueRange.of(1, 28, 31);
        ValueAssertions.assertValueEquals(test.isValidValue(0), false);
        ValueAssertions.assertValueEquals(test.isValidValue(1), true);
        ValueAssertions.assertValueEquals(test.isValidValue(2), true);
        ValueAssertions.assertValueEquals(test.isValidValue(30), true);
        ValueAssertions.assertValueEquals(test.isValidValue(31), true);
        ValueAssertions.assertValueEquals(test.isValidValue(32), false);
    }

    //-----------------------------------------------------------------------
    // isValidIntValue(long)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_isValidValue_long_int() {
        ValueRange test = ValueRange.of(1, 28, 31);
        ValueAssertions.assertValueEquals(test.isValidValue(0), false);
        ValueAssertions.assertValueEquals(test.isValidValue(1), true);
        ValueAssertions.assertValueEquals(test.isValidValue(31), true);
        ValueAssertions.assertValueEquals(test.isValidValue(32), false);
    }

    @org.junit.jupiter.api.Test
    public void test_isValidValue_long_long() {
        ValueRange test = ValueRange.of(1, 28, Integer.MAX_VALUE + 1L);
        ValueAssertions.assertValueEquals(test.isValidIntValue(0), false);
        ValueAssertions.assertValueEquals(test.isValidIntValue(1), false);
        ValueAssertions.assertValueEquals(test.isValidIntValue(31), false);
        ValueAssertions.assertValueEquals(test.isValidIntValue(32), false);
    }

    //-----------------------------------------------------------------------
    // checkValidValue
    //-----------------------------------------------------------------------
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_valid")
    public void test_of_checkValidValue(long sMin, long lMin, long sMax, long lMax) {
        ValueRange test = ValueRange.of(sMin, lMin, sMax, lMax);
        ValueAssertions.assertValueEquals(test.checkValidIntValue(sMin, null), sMin);
        ValueAssertions.assertValueEquals(test.checkValidIntValue(lMin, null), lMin);
        ValueAssertions.assertValueEquals(test.checkValidIntValue(sMax, null), sMax);
        ValueAssertions.assertValueEquals(test.checkValidIntValue(lMax, null), lMax);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_valid")
    public void test_of_checkValidValueMinException(long sMin, long lMin, long sMax, long lMax) {
        Assertions.assertThrows(DateTimeException.class, () -> {
            ValueRange test = ValueRange.of(sMin, lMin, sMax, lMax);
            test.checkValidIntValue(sMin-1, null);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_valid")
    public void test_of_checkValidValueMaxException(long sMin, long lMin, long sMax, long lMax) {
        Assertions.assertThrows(DateTimeException.class, () -> {
            ValueRange test = ValueRange.of(sMin, lMin, sMax, lMax);
            test.checkValidIntValue(lMax+1, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_checkValidValueUnsupported_long_long() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            ValueRange test = ValueRange.of(1, 28, Integer.MAX_VALUE + 1L);
            test.checkValidIntValue(0, (ChronoField)null);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_checkValidValueInvalid_long_long() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            ValueRange test = ValueRange.of(1, 28, Integer.MAX_VALUE + 1L);
            test.checkValidIntValue(Integer.MAX_VALUE + 2L, (ChronoField)null);
        });
    }

    //-----------------------------------------------------------------------
    // equals() / hashCode()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_equals1() {
        ValueRange a = ValueRange.of(1, 2, 3, 4);
        ValueRange b = ValueRange.of(1, 2, 3, 4);
        ValueAssertions.assertValueEquals(a.equals(a), true);
        ValueAssertions.assertValueEquals(a.equals(b), true);
        ValueAssertions.assertValueEquals(b.equals(a), true);
        ValueAssertions.assertValueEquals(b.equals(b), true);
        ValueAssertions.assertValueEquals(a.hashCode() == b.hashCode(), true);
    }

    @org.junit.jupiter.api.Test
    public void test_equals2() {
        ValueRange a = ValueRange.of(1, 2, 3, 4);
        ValueAssertions.assertValueEquals(a.equals(ValueRange.of(0, 2, 3, 4)), false);
        ValueAssertions.assertValueEquals(a.equals(ValueRange.of(1, 3, 3, 4)), false);
        ValueAssertions.assertValueEquals(a.equals(ValueRange.of(1, 2, 4, 4)), false);
        ValueAssertions.assertValueEquals(a.equals(ValueRange.of(1, 2, 3, 5)), false);
    }

    @org.junit.jupiter.api.Test
    public void test_equals_otherType() {
        ValueRange a = ValueRange.of(1, 12);
        ValueAssertions.assertValueEquals(a.equals("Rubbish"), false);
    }

    @org.junit.jupiter.api.Test
    public void test_equals_null() {
        ValueRange a = ValueRange.of(1, 12);
        ValueAssertions.assertValueEquals(a.equals(null), false);
    }

    //-----------------------------------------------------------------------
    // toString()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_toString() {
        ValueAssertions.assertValueEquals(ValueRange.of(1, 1, 4, 4).toString(), "1 - 4");
        ValueAssertions.assertValueEquals(ValueRange.of(1, 1, 3, 4).toString(), "1 - 3/4");
        ValueAssertions.assertValueEquals(ValueRange.of(1, 2, 3, 4).toString(), "1/2 - 3/4");
        ValueAssertions.assertValueEquals(ValueRange.of(1, 2, 4, 4).toString(), "1/2 - 4");
    }

}
