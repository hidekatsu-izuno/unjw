/*
 * Copyright (c) 2012, 2013, Oracle and/or its affiliates. All rights reserved.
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
 * Copyright (c) 2008-2012, Stephen Colebourne & Michael Nascimento Santos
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
package tck.java.time;

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import static java.time.temporal.ChronoField.MONTH_OF_YEAR;

import java.time.DateTimeException;
import java.time.LocalDate;
import java.time.LocalTime;
import java.time.Month;
import java.time.chrono.IsoChronology;
import java.time.format.TextStyle;
import java.time.temporal.ChronoField;
import java.time.temporal.ChronoUnit;
import java.time.temporal.JulianFields;
import java.time.temporal.TemporalAccessor;
import java.time.temporal.TemporalField;
import java.time.temporal.TemporalQueries;
import java.time.temporal.TemporalQuery;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;




/**
 * Test Month.
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)

public class TCKMonth extends AbstractDateTimeTest {

    private static final int MAX_LENGTH = 12;

    //-----------------------------------------------------------------------
    @Override
    protected List<TemporalAccessor> samples() {
        TemporalAccessor[] array = {Month.JANUARY, Month.JUNE, Month.DECEMBER, };
        return Arrays.asList(array);
    }

    @Override
    protected List<TemporalField> validFields() {
        TemporalField[] array = {
            MONTH_OF_YEAR,
        };
        return Arrays.asList(array);
    }

    @Override
    protected List<TemporalField> invalidFields() {
        List<TemporalField> list = new ArrayList<>(Arrays.<TemporalField>asList(ChronoField.values()));
        list.removeAll(validFields());
        list.add(JulianFields.JULIAN_DAY);
        list.add(JulianFields.MODIFIED_JULIAN_DAY);
        list.add(JulianFields.RATA_DIE);
        return list;
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_factory_int_singleton() {
        for (int i = 1; i <= MAX_LENGTH; i++) {
            Month test = Month.of(i);
            ValueAssertions.assertValueEquals(test.getValue(), i);
        }
    }

    @org.junit.jupiter.api.Test
    public void test_factory_int_tooLow() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            Month.of(0);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_factory_int_tooHigh() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            Month.of(13);
        });
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_factory_CalendricalObject() {
        ValueAssertions.assertValueEquals(Month.from(LocalDate.of(2011, 6, 6)), Month.JUNE);
    }

    @org.junit.jupiter.api.Test
    public void test_factory_CalendricalObject_invalid_noDerive() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            Month.from(LocalTime.of(12, 30));
        });
    }

    @org.junit.jupiter.api.Test
    public void test_factory_CalendricalObject_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Month.from((TemporalAccessor) null);
        });
    }

    //-----------------------------------------------------------------------
    // isSupported(TemporalField)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_isSupported_TemporalField() {
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported((TemporalField) null), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.NANO_OF_SECOND), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.NANO_OF_DAY), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.MICRO_OF_SECOND), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.MICRO_OF_DAY), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.MILLI_OF_SECOND), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.MILLI_OF_DAY), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.SECOND_OF_MINUTE), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.SECOND_OF_DAY), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.MINUTE_OF_HOUR), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.MINUTE_OF_DAY), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.HOUR_OF_AMPM), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.CLOCK_HOUR_OF_AMPM), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.HOUR_OF_DAY), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.CLOCK_HOUR_OF_DAY), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.AMPM_OF_DAY), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.DAY_OF_WEEK), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.ALIGNED_DAY_OF_WEEK_IN_MONTH), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.ALIGNED_DAY_OF_WEEK_IN_YEAR), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.DAY_OF_MONTH), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.DAY_OF_YEAR), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.EPOCH_DAY), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.ALIGNED_WEEK_OF_MONTH), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.ALIGNED_WEEK_OF_YEAR), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.MONTH_OF_YEAR), true);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.PROLEPTIC_MONTH), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.YEAR), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.YEAR_OF_ERA), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.ERA), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.INSTANT_SECONDS), false);
        ValueAssertions.assertValueEquals(Month.AUGUST.isSupported(ChronoField.OFFSET_SECONDS), false);
    }

    //-----------------------------------------------------------------------
    // get(TemporalField)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_get_TemporalField() {
        ValueAssertions.assertValueEquals(Month.JULY.get(ChronoField.MONTH_OF_YEAR), 7);
    }

    @org.junit.jupiter.api.Test
    public void test_getLong_TemporalField() {
        ValueAssertions.assertValueEquals(Month.JULY.getLong(ChronoField.MONTH_OF_YEAR), 7);
    }

    //-----------------------------------------------------------------------
    // query(TemporalQuery)
    //-----------------------------------------------------------------------
    
    Object[][] data_query() {
        return new Object[][] {
                {Month.JUNE, TemporalQueries.chronology(), IsoChronology.INSTANCE},
                {Month.JUNE, TemporalQueries.zoneId(), null},
                {Month.JUNE, TemporalQueries.precision(), ChronoUnit.MONTHS},
                {Month.JUNE, TemporalQueries.zone(), null},
                {Month.JUNE, TemporalQueries.offset(), null},
                {Month.JUNE, TemporalQueries.localDate(), null},
                {Month.JUNE, TemporalQueries.localTime(), null},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_query")
    public <T> void test_query(TemporalAccessor temporal, TemporalQuery<T> query, T expected) {
        ValueAssertions.assertValueEquals(temporal.query(query), expected);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_query")
    public <T> void test_queryFrom(TemporalAccessor temporal, TemporalQuery<T> query, T expected) {
        ValueAssertions.assertValueEquals(query.queryFrom(temporal), expected);
    }

    @org.junit.jupiter.api.Test
    public void test_query_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Month.JUNE.query(null);
        });
    }

    //-----------------------------------------------------------------------
    // getText()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_getText() {
        ValueAssertions.assertValueEquals(Month.JANUARY.getDisplayName(TextStyle.SHORT, Locale.US), "Jan");
    }

    @org.junit.jupiter.api.Test
    public void test_getText_nullStyle() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Month.JANUARY.getDisplayName(null, Locale.US);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_getText_nullLocale() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Month.JANUARY.getDisplayName(TextStyle.FULL, null);
        });
    }

    //-----------------------------------------------------------------------
    // plus(long), plus(long,unit)
    //-----------------------------------------------------------------------
    
    Object[][] data_plus() {
        return new Object[][] {
            {1, -13, 12},
            {1, -12, 1},
            {1, -11, 2},
            {1, -10, 3},
            {1, -9, 4},
            {1, -8, 5},
            {1, -7, 6},
            {1, -6, 7},
            {1, -5, 8},
            {1, -4, 9},
            {1, -3, 10},
            {1, -2, 11},
            {1, -1, 12},
            {1, 0, 1},
            {1, 1, 2},
            {1, 2, 3},
            {1, 3, 4},
            {1, 4, 5},
            {1, 5, 6},
            {1, 6, 7},
            {1, 7, 8},
            {1, 8, 9},
            {1, 9, 10},
            {1, 10, 11},
            {1, 11, 12},
            {1, 12, 1},
            {1, 13, 2},

            {1, 1, 2},
            {2, 1, 3},
            {3, 1, 4},
            {4, 1, 5},
            {5, 1, 6},
            {6, 1, 7},
            {7, 1, 8},
            {8, 1, 9},
            {9, 1, 10},
            {10, 1, 11},
            {11, 1, 12},
            {12, 1, 1},

            {1, -1, 12},
            {2, -1, 1},
            {3, -1, 2},
            {4, -1, 3},
            {5, -1, 4},
            {6, -1, 5},
            {7, -1, 6},
            {8, -1, 7},
            {9, -1, 8},
            {10, -1, 9},
            {11, -1, 10},
            {12, -1, 11},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_plus")
    public void test_plus_long(int base, long amount, int expected) {
        ValueAssertions.assertValueEquals(Month.of(base).plus(amount), Month.of(expected));
    }

    //-----------------------------------------------------------------------
    // minus(long), minus(long,unit)
    //-----------------------------------------------------------------------
    
    Object[][] data_minus() {
        return new Object[][] {
            {1, -13, 2},
            {1, -12, 1},
            {1, -11, 12},
            {1, -10, 11},
            {1, -9, 10},
            {1, -8, 9},
            {1, -7, 8},
            {1, -6, 7},
            {1, -5, 6},
            {1, -4, 5},
            {1, -3, 4},
            {1, -2, 3},
            {1, -1, 2},
            {1, 0, 1},
            {1, 1, 12},
            {1, 2, 11},
            {1, 3, 10},
            {1, 4, 9},
            {1, 5, 8},
            {1, 6, 7},
            {1, 7, 6},
            {1, 8, 5},
            {1, 9, 4},
            {1, 10, 3},
            {1, 11, 2},
            {1, 12, 1},
            {1, 13, 12},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_minus")
    public void test_minus_long(int base, long amount, int expected) {
        ValueAssertions.assertValueEquals(Month.of(base).minus(amount), Month.of(expected));
    }

    //-----------------------------------------------------------------------
    // length(boolean)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_length_boolean_notLeapYear() {
        ValueAssertions.assertValueEquals(Month.JANUARY.length(false), 31);
        ValueAssertions.assertValueEquals(Month.FEBRUARY.length(false), 28);
        ValueAssertions.assertValueEquals(Month.MARCH.length(false), 31);
        ValueAssertions.assertValueEquals(Month.APRIL.length(false), 30);
        ValueAssertions.assertValueEquals(Month.MAY.length(false), 31);
        ValueAssertions.assertValueEquals(Month.JUNE.length(false), 30);
        ValueAssertions.assertValueEquals(Month.JULY.length(false), 31);
        ValueAssertions.assertValueEquals(Month.AUGUST.length(false), 31);
        ValueAssertions.assertValueEquals(Month.SEPTEMBER.length(false), 30);
        ValueAssertions.assertValueEquals(Month.OCTOBER.length(false), 31);
        ValueAssertions.assertValueEquals(Month.NOVEMBER.length(false), 30);
        ValueAssertions.assertValueEquals(Month.DECEMBER.length(false), 31);
    }

    @org.junit.jupiter.api.Test
    public void test_length_boolean_leapYear() {
        ValueAssertions.assertValueEquals(Month.JANUARY.length(true), 31);
        ValueAssertions.assertValueEquals(Month.FEBRUARY.length(true), 29);
        ValueAssertions.assertValueEquals(Month.MARCH.length(true), 31);
        ValueAssertions.assertValueEquals(Month.APRIL.length(true), 30);
        ValueAssertions.assertValueEquals(Month.MAY.length(true), 31);
        ValueAssertions.assertValueEquals(Month.JUNE.length(true), 30);
        ValueAssertions.assertValueEquals(Month.JULY.length(true), 31);
        ValueAssertions.assertValueEquals(Month.AUGUST.length(true), 31);
        ValueAssertions.assertValueEquals(Month.SEPTEMBER.length(true), 30);
        ValueAssertions.assertValueEquals(Month.OCTOBER.length(true), 31);
        ValueAssertions.assertValueEquals(Month.NOVEMBER.length(true), 30);
        ValueAssertions.assertValueEquals(Month.DECEMBER.length(true), 31);
    }

    //-----------------------------------------------------------------------
    // minLength()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_minLength() {
        ValueAssertions.assertValueEquals(Month.JANUARY.minLength(), 31);
        ValueAssertions.assertValueEquals(Month.FEBRUARY.minLength(), 28);
        ValueAssertions.assertValueEquals(Month.MARCH.minLength(), 31);
        ValueAssertions.assertValueEquals(Month.APRIL.minLength(), 30);
        ValueAssertions.assertValueEquals(Month.MAY.minLength(), 31);
        ValueAssertions.assertValueEquals(Month.JUNE.minLength(), 30);
        ValueAssertions.assertValueEquals(Month.JULY.minLength(), 31);
        ValueAssertions.assertValueEquals(Month.AUGUST.minLength(), 31);
        ValueAssertions.assertValueEquals(Month.SEPTEMBER.minLength(), 30);
        ValueAssertions.assertValueEquals(Month.OCTOBER.minLength(), 31);
        ValueAssertions.assertValueEquals(Month.NOVEMBER.minLength(), 30);
        ValueAssertions.assertValueEquals(Month.DECEMBER.minLength(), 31);
    }

    //-----------------------------------------------------------------------
    // maxLength()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_maxLength() {
        ValueAssertions.assertValueEquals(Month.JANUARY.maxLength(), 31);
        ValueAssertions.assertValueEquals(Month.FEBRUARY.maxLength(), 29);
        ValueAssertions.assertValueEquals(Month.MARCH.maxLength(), 31);
        ValueAssertions.assertValueEquals(Month.APRIL.maxLength(), 30);
        ValueAssertions.assertValueEquals(Month.MAY.maxLength(), 31);
        ValueAssertions.assertValueEquals(Month.JUNE.maxLength(), 30);
        ValueAssertions.assertValueEquals(Month.JULY.maxLength(), 31);
        ValueAssertions.assertValueEquals(Month.AUGUST.maxLength(), 31);
        ValueAssertions.assertValueEquals(Month.SEPTEMBER.maxLength(), 30);
        ValueAssertions.assertValueEquals(Month.OCTOBER.maxLength(), 31);
        ValueAssertions.assertValueEquals(Month.NOVEMBER.maxLength(), 30);
        ValueAssertions.assertValueEquals(Month.DECEMBER.maxLength(), 31);
    }

    //-----------------------------------------------------------------------
    // firstDayOfYear(boolean)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_firstDayOfYear_notLeapYear() {
        ValueAssertions.assertValueEquals(Month.JANUARY.firstDayOfYear(false), 1);
        ValueAssertions.assertValueEquals(Month.FEBRUARY.firstDayOfYear(false), 1 + 31);
        ValueAssertions.assertValueEquals(Month.MARCH.firstDayOfYear(false), 1 + 31 + 28);
        ValueAssertions.assertValueEquals(Month.APRIL.firstDayOfYear(false), 1 + 31 + 28 + 31);
        ValueAssertions.assertValueEquals(Month.MAY.firstDayOfYear(false), 1 + 31 + 28 + 31 + 30);
        ValueAssertions.assertValueEquals(Month.JUNE.firstDayOfYear(false), 1 + 31 + 28 + 31 + 30 + 31);
        ValueAssertions.assertValueEquals(Month.JULY.firstDayOfYear(false), 1 + 31 + 28 + 31 + 30 + 31 + 30);
        ValueAssertions.assertValueEquals(Month.AUGUST.firstDayOfYear(false), 1 + 31 + 28 + 31 + 30 + 31 + 30 + 31);
        ValueAssertions.assertValueEquals(Month.SEPTEMBER.firstDayOfYear(false), 1 + 31 + 28 + 31 + 30 + 31 + 30 + 31 + 31);
        ValueAssertions.assertValueEquals(Month.OCTOBER.firstDayOfYear(false), 1 + 31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 + 30);
        ValueAssertions.assertValueEquals(Month.NOVEMBER.firstDayOfYear(false), 1 + 31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31);
        ValueAssertions.assertValueEquals(Month.DECEMBER.firstDayOfYear(false), 1 + 31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31 + 30);
    }

    @org.junit.jupiter.api.Test
    public void test_firstDayOfYear_leapYear() {
        ValueAssertions.assertValueEquals(Month.JANUARY.firstDayOfYear(true), 1);
        ValueAssertions.assertValueEquals(Month.FEBRUARY.firstDayOfYear(true), 1 + 31);
        ValueAssertions.assertValueEquals(Month.MARCH.firstDayOfYear(true), 1 + 31 + 29);
        ValueAssertions.assertValueEquals(Month.APRIL.firstDayOfYear(true), 1 + 31 + 29 + 31);
        ValueAssertions.assertValueEquals(Month.MAY.firstDayOfYear(true), 1 + 31 + 29 + 31 + 30);
        ValueAssertions.assertValueEquals(Month.JUNE.firstDayOfYear(true), 1 + 31 + 29 + 31 + 30 + 31);
        ValueAssertions.assertValueEquals(Month.JULY.firstDayOfYear(true), 1 + 31 + 29 + 31 + 30 + 31 + 30);
        ValueAssertions.assertValueEquals(Month.AUGUST.firstDayOfYear(true), 1 + 31 + 29 + 31 + 30 + 31 + 30 + 31);
        ValueAssertions.assertValueEquals(Month.SEPTEMBER.firstDayOfYear(true), 1 + 31 + 29 + 31 + 30 + 31 + 30 + 31 + 31);
        ValueAssertions.assertValueEquals(Month.OCTOBER.firstDayOfYear(true), 1 + 31 + 29 + 31 + 30 + 31 + 30 + 31 + 31 + 30);
        ValueAssertions.assertValueEquals(Month.NOVEMBER.firstDayOfYear(true), 1 + 31 + 29 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31);
        ValueAssertions.assertValueEquals(Month.DECEMBER.firstDayOfYear(true), 1 + 31 + 29 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31 + 30);
    }

    //-----------------------------------------------------------------------
    // firstMonthOfQuarter()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_firstMonthOfQuarter() {
        ValueAssertions.assertValueEquals(Month.JANUARY.firstMonthOfQuarter(), Month.JANUARY);
        ValueAssertions.assertValueEquals(Month.FEBRUARY.firstMonthOfQuarter(), Month.JANUARY);
        ValueAssertions.assertValueEquals(Month.MARCH.firstMonthOfQuarter(), Month.JANUARY);
        ValueAssertions.assertValueEquals(Month.APRIL.firstMonthOfQuarter(), Month.APRIL);
        ValueAssertions.assertValueEquals(Month.MAY.firstMonthOfQuarter(), Month.APRIL);
        ValueAssertions.assertValueEquals(Month.JUNE.firstMonthOfQuarter(), Month.APRIL);
        ValueAssertions.assertValueEquals(Month.JULY.firstMonthOfQuarter(), Month.JULY);
        ValueAssertions.assertValueEquals(Month.AUGUST.firstMonthOfQuarter(), Month.JULY);
        ValueAssertions.assertValueEquals(Month.SEPTEMBER.firstMonthOfQuarter(), Month.JULY);
        ValueAssertions.assertValueEquals(Month.OCTOBER.firstMonthOfQuarter(), Month.OCTOBER);
        ValueAssertions.assertValueEquals(Month.NOVEMBER.firstMonthOfQuarter(), Month.OCTOBER);
        ValueAssertions.assertValueEquals(Month.DECEMBER.firstMonthOfQuarter(), Month.OCTOBER);
    }

    //-----------------------------------------------------------------------
    // toString()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_toString() {
        ValueAssertions.assertValueEquals(Month.JANUARY.toString(), "JANUARY");
        ValueAssertions.assertValueEquals(Month.FEBRUARY.toString(), "FEBRUARY");
        ValueAssertions.assertValueEquals(Month.MARCH.toString(), "MARCH");
        ValueAssertions.assertValueEquals(Month.APRIL.toString(), "APRIL");
        ValueAssertions.assertValueEquals(Month.MAY.toString(), "MAY");
        ValueAssertions.assertValueEquals(Month.JUNE.toString(), "JUNE");
        ValueAssertions.assertValueEquals(Month.JULY.toString(), "JULY");
        ValueAssertions.assertValueEquals(Month.AUGUST.toString(), "AUGUST");
        ValueAssertions.assertValueEquals(Month.SEPTEMBER.toString(), "SEPTEMBER");
        ValueAssertions.assertValueEquals(Month.OCTOBER.toString(), "OCTOBER");
        ValueAssertions.assertValueEquals(Month.NOVEMBER.toString(), "NOVEMBER");
        ValueAssertions.assertValueEquals(Month.DECEMBER.toString(), "DECEMBER");
    }

    //-----------------------------------------------------------------------
    // generated methods
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_enum() {
        ValueAssertions.assertValueEquals(Month.valueOf("JANUARY"), Month.JANUARY);
        ValueAssertions.assertValueEquals(Month.values()[0], Month.JANUARY);
    }

}
