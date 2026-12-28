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
 * Copyright (c) 2007-2012, Stephen Colebourne & Michael Nascimento Santos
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
package tck.java.time.temporal;

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import static java.time.DayOfWeek.MONDAY;
import static java.time.DayOfWeek.TUESDAY;
import static java.time.Month.DECEMBER;
import static java.time.Month.JANUARY;

import java.time.DayOfWeek;
import java.time.LocalDate;
import java.time.Month;
import java.time.temporal.TemporalAdjuster;
import java.time.temporal.TemporalAdjusters;




/**
 * Test TemporalAdjusters.
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)

public class TCKTemporalAdjusters {

    //-----------------------------------------------------------------------
    // ofDateAdjuster()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_ofDateAdjuster() {
        TemporalAdjuster test = TemporalAdjusters.ofDateAdjuster(date -> date.plusDays(2));
        ValueAssertions.assertValueEquals(LocalDate.of(2012, 6, 30).with(test), LocalDate.of(2012, 7, 2));
    }

    @org.junit.jupiter.api.Test
    public void factory_ofDateAdjuster_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TemporalAdjusters.ofDateAdjuster(null);
        });
    }


    //-----------------------------------------------------------------------
    // firstDayOfMonth()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_firstDayOfMonth() {
        Assertions.assertNotNull(TemporalAdjusters.firstDayOfMonth());
    }

    @org.junit.jupiter.api.Test
    public void test_firstDayOfMonth_nonLeap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(false); i++) {
                LocalDate date = date(2007, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.firstDayOfMonth().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), 2007);
                ValueAssertions.assertValueEquals(test.getMonth(), month);
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), 1);
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void test_firstDayOfMonth_leap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(true); i++) {
                LocalDate date = date(2008, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.firstDayOfMonth().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), 2008);
                ValueAssertions.assertValueEquals(test.getMonth(), month);
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), 1);
            }
        }
    }

    //-----------------------------------------------------------------------
    // lastDayOfMonth()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_lastDayOfMonth() {
        Assertions.assertNotNull(TemporalAdjusters.lastDayOfMonth());
    }

    @org.junit.jupiter.api.Test
    public void test_lastDayOfMonth_nonLeap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(false); i++) {
                LocalDate date = date(2007, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.lastDayOfMonth().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), 2007);
                ValueAssertions.assertValueEquals(test.getMonth(), month);
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), month.length(false));
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void test_lastDayOfMonth_leap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(true); i++) {
                LocalDate date = date(2008, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.lastDayOfMonth().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), 2008);
                ValueAssertions.assertValueEquals(test.getMonth(), month);
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), month.length(true));
            }
        }
    }

    //-----------------------------------------------------------------------
    // firstDayOfNextMonth()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_firstDayOfNextMonth() {
        Assertions.assertNotNull(TemporalAdjusters.firstDayOfNextMonth());
    }

    @org.junit.jupiter.api.Test
    public void test_firstDayOfNextMonth_nonLeap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(false); i++) {
                LocalDate date = date(2007, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.firstDayOfNextMonth().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), month == DECEMBER ? 2008 : 2007);
                ValueAssertions.assertValueEquals(test.getMonth(), month.plus(1));
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), 1);
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void test_firstDayOfNextMonth_leap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(true); i++) {
                LocalDate date = date(2008, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.firstDayOfNextMonth().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), month == DECEMBER ? 2009 : 2008);
                ValueAssertions.assertValueEquals(test.getMonth(), month.plus(1));
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), 1);
            }
        }
    }

    //-----------------------------------------------------------------------
    // firstDayOfYear()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_firstDayOfYear() {
        Assertions.assertNotNull(TemporalAdjusters.firstDayOfYear());
    }

    @org.junit.jupiter.api.Test
    public void test_firstDayOfYear_nonLeap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(false); i++) {
                LocalDate date = date(2007, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.firstDayOfYear().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), 2007);
                ValueAssertions.assertValueEquals(test.getMonth(), Month.JANUARY);
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), 1);
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void test_firstDayOfYear_leap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(true); i++) {
                LocalDate date = date(2008, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.firstDayOfYear().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), 2008);
                ValueAssertions.assertValueEquals(test.getMonth(), Month.JANUARY);
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), 1);
            }
        }
    }

    //-----------------------------------------------------------------------
    // lastDayOfYear()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_lastDayOfYear() {
        Assertions.assertNotNull(TemporalAdjusters.lastDayOfYear());
    }

    @org.junit.jupiter.api.Test
    public void test_lastDayOfYear_nonLeap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(false); i++) {
                LocalDate date = date(2007, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.lastDayOfYear().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), 2007);
                ValueAssertions.assertValueEquals(test.getMonth(), Month.DECEMBER);
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), 31);
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void test_lastDayOfYear_leap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(true); i++) {
                LocalDate date = date(2008, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.lastDayOfYear().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), 2008);
                ValueAssertions.assertValueEquals(test.getMonth(), Month.DECEMBER);
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), 31);
            }
        }
    }

    //-----------------------------------------------------------------------
    // firstDayOfNextYear()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_firstDayOfNextYear() {
        Assertions.assertNotNull(TemporalAdjusters.firstDayOfNextYear());
    }

    @org.junit.jupiter.api.Test
    public void test_firstDayOfNextYear_nonLeap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(false); i++) {
                LocalDate date = date(2007, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.firstDayOfNextYear().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), 2008);
                ValueAssertions.assertValueEquals(test.getMonth(), JANUARY);
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), 1);
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void test_firstDayOfNextYear_leap() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(true); i++) {
                LocalDate date = date(2008, month, i);
                LocalDate test = (LocalDate) TemporalAdjusters.firstDayOfNextYear().adjustInto(date);
                ValueAssertions.assertValueEquals(test.getYear(), 2009);
                ValueAssertions.assertValueEquals(test.getMonth(), JANUARY);
                ValueAssertions.assertValueEquals(test.getDayOfMonth(), 1);
            }
        }
    }

    //-----------------------------------------------------------------------
    // dayOfWeekInMonth()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_dayOfWeekInMonth() {
        Assertions.assertNotNull(TemporalAdjusters.dayOfWeekInMonth(1, MONDAY));
    }

    @org.junit.jupiter.api.Test
    public void factory_dayOfWeekInMonth_nullDayOfWeek() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TemporalAdjusters.dayOfWeekInMonth(1, null);
        });
    }

    
    Object[][] data_dayOfWeekInMonth_positive() {
        return new Object[][] {
            {2011, 1, TUESDAY, date(2011, 1, 4)},
            {2011, 2, TUESDAY, date(2011, 2, 1)},
            {2011, 3, TUESDAY, date(2011, 3, 1)},
            {2011, 4, TUESDAY, date(2011, 4, 5)},
            {2011, 5, TUESDAY, date(2011, 5, 3)},
            {2011, 6, TUESDAY, date(2011, 6, 7)},
            {2011, 7, TUESDAY, date(2011, 7, 5)},
            {2011, 8, TUESDAY, date(2011, 8, 2)},
            {2011, 9, TUESDAY, date(2011, 9, 6)},
            {2011, 10, TUESDAY, date(2011, 10, 4)},
            {2011, 11, TUESDAY, date(2011, 11, 1)},
            {2011, 12, TUESDAY, date(2011, 12, 6)},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_dayOfWeekInMonth_positive")
    public void test_dayOfWeekInMonth_positive(int year, int month, DayOfWeek dow, LocalDate expected) {
        for (int ordinal = 1; ordinal <= 5; ordinal++) {
            for (int day = 1; day <= Month.of(month).length(false); day++) {
                LocalDate date = date(year, month, day);
                LocalDate test = (LocalDate) TemporalAdjusters.dayOfWeekInMonth(ordinal, dow).adjustInto(date);
                ValueAssertions.assertValueEquals(test, expected.plusWeeks(ordinal - 1));
            }
        }
    }

    
    Object[][] data_dayOfWeekInMonth_zero() {
        return new Object[][] {
            {2011, 1, TUESDAY, date(2010, 12, 28)},
            {2011, 2, TUESDAY, date(2011, 1, 25)},
            {2011, 3, TUESDAY, date(2011, 2, 22)},
            {2011, 4, TUESDAY, date(2011, 3, 29)},
            {2011, 5, TUESDAY, date(2011, 4, 26)},
            {2011, 6, TUESDAY, date(2011, 5, 31)},
            {2011, 7, TUESDAY, date(2011, 6, 28)},
            {2011, 8, TUESDAY, date(2011, 7, 26)},
            {2011, 9, TUESDAY, date(2011, 8, 30)},
            {2011, 10, TUESDAY, date(2011, 9, 27)},
            {2011, 11, TUESDAY, date(2011, 10, 25)},
            {2011, 12, TUESDAY, date(2011, 11, 29)},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_dayOfWeekInMonth_zero")
    public void test_dayOfWeekInMonth_zero(int year, int month, DayOfWeek dow, LocalDate expected) {
        for (int day = 1; day <= Month.of(month).length(false); day++) {
            LocalDate date = date(year, month, day);
            LocalDate test = (LocalDate) TemporalAdjusters.dayOfWeekInMonth(0, dow).adjustInto(date);
            ValueAssertions.assertValueEquals(test, expected);
        }
    }

    
    Object[][] data_dayOfWeekInMonth_negative() {
        return new Object[][] {
            {2011, 1, TUESDAY, date(2011, 1, 25)},
            {2011, 2, TUESDAY, date(2011, 2, 22)},
            {2011, 3, TUESDAY, date(2011, 3, 29)},
            {2011, 4, TUESDAY, date(2011, 4, 26)},
            {2011, 5, TUESDAY, date(2011, 5, 31)},
            {2011, 6, TUESDAY, date(2011, 6, 28)},
            {2011, 7, TUESDAY, date(2011, 7, 26)},
            {2011, 8, TUESDAY, date(2011, 8, 30)},
            {2011, 9, TUESDAY, date(2011, 9, 27)},
            {2011, 10, TUESDAY, date(2011, 10, 25)},
            {2011, 11, TUESDAY, date(2011, 11, 29)},
            {2011, 12, TUESDAY, date(2011, 12, 27)},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_dayOfWeekInMonth_negative")
    public void test_dayOfWeekInMonth_negative(int year, int month, DayOfWeek dow, LocalDate expected) {
        for (int ordinal = 0; ordinal < 5; ordinal++) {
            for (int day = 1; day <= Month.of(month).length(false); day++) {
                LocalDate date = date(year, month, day);
                LocalDate test = (LocalDate) TemporalAdjusters.dayOfWeekInMonth(-1 - ordinal, dow).adjustInto(date);
                ValueAssertions.assertValueEquals(test, expected.minusWeeks(ordinal));
            }
        }
    }

    //-----------------------------------------------------------------------
    // firstInMonth()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_firstInMonth() {
        Assertions.assertNotNull(TemporalAdjusters.firstInMonth(MONDAY));
    }

    @org.junit.jupiter.api.Test
    public void factory_firstInMonth_nullDayOfWeek() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TemporalAdjusters.firstInMonth(null);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_dayOfWeekInMonth_positive")
    public void test_firstInMonth(int year, int month, DayOfWeek dow, LocalDate expected) {
        for (int day = 1; day <= Month.of(month).length(false); day++) {
            LocalDate date = date(year, month, day);
            LocalDate test = (LocalDate) TemporalAdjusters.firstInMonth(dow).adjustInto(date);
            ValueAssertions.assertValueEquals(test, expected, "day-of-month=" + day);
        }
    }

    //-----------------------------------------------------------------------
    // lastInMonth()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_lastInMonth() {
        Assertions.assertNotNull(TemporalAdjusters.lastInMonth(MONDAY));
    }

    @org.junit.jupiter.api.Test
    public void factory_lastInMonth_nullDayOfWeek() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TemporalAdjusters.lastInMonth(null);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_dayOfWeekInMonth_negative")
    public void test_lastInMonth(int year, int month, DayOfWeek dow, LocalDate expected) {
        for (int day = 1; day <= Month.of(month).length(false); day++) {
            LocalDate date = date(year, month, day);
            LocalDate test = (LocalDate) TemporalAdjusters.lastInMonth(dow).adjustInto(date);
            ValueAssertions.assertValueEquals(test, expected, "day-of-month=" + day);
        }
    }

    //-----------------------------------------------------------------------
    // next()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_next() {
        Assertions.assertNotNull(TemporalAdjusters.next(MONDAY));
    }

    @org.junit.jupiter.api.Test
    public void factory_next_nullDayOfWeek() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TemporalAdjusters.next(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_next() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(false); i++) {
                LocalDate date = date(2007, month, i);

                for (DayOfWeek dow : DayOfWeek.values()) {
                    LocalDate test = (LocalDate) TemporalAdjusters.next(dow).adjustInto(date);

                    Assertions.assertSame(test.getDayOfWeek(), dow, date + " " + test);

                    if (test.getYear() == 2007) {
                        int dayDiff = test.getDayOfYear() - date.getDayOfYear();
                        Assertions.assertTrue(dayDiff > 0 && dayDiff < 8);
                    } else {
                        Assertions.assertSame(month, Month.DECEMBER);
                        Assertions.assertTrue(date.getDayOfMonth() > 24);
                        ValueAssertions.assertValueEquals(test.getYear(), 2008);
                        Assertions.assertSame(test.getMonth(), Month.JANUARY);
                        Assertions.assertTrue(test.getDayOfMonth() < 8);
                    }
                }
            }
        }
    }

    //-----------------------------------------------------------------------
    // nextOrSame()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_nextOrCurrent() {
        Assertions.assertNotNull(TemporalAdjusters.nextOrSame(MONDAY));
    }

    @org.junit.jupiter.api.Test
    public void factory_nextOrCurrent_nullDayOfWeek() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TemporalAdjusters.nextOrSame(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_nextOrCurrent() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(false); i++) {
                LocalDate date = date(2007, month, i);

                for (DayOfWeek dow : DayOfWeek.values()) {
                    LocalDate test = (LocalDate) TemporalAdjusters.nextOrSame(dow).adjustInto(date);

                    Assertions.assertSame(test.getDayOfWeek(), dow);

                    if (test.getYear() == 2007) {
                        int dayDiff = test.getDayOfYear() - date.getDayOfYear();
                        Assertions.assertTrue(dayDiff < 8);
                        ValueAssertions.assertValueEquals(date.equals(test), date.getDayOfWeek() == dow);
                    } else {
                        Assertions.assertFalse(date.getDayOfWeek() == dow);
                        Assertions.assertSame(month, Month.DECEMBER);
                        Assertions.assertTrue(date.getDayOfMonth() > 24);
                        ValueAssertions.assertValueEquals(test.getYear(), 2008);
                        Assertions.assertSame(test.getMonth(), Month.JANUARY);
                        Assertions.assertTrue(test.getDayOfMonth() < 8);
                    }
                }
            }
        }
    }

    //-----------------------------------------------------------------------
    // previous()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_previous() {
        Assertions.assertNotNull(TemporalAdjusters.previous(MONDAY));
    }

    @org.junit.jupiter.api.Test
    public void factory_previous_nullDayOfWeek() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TemporalAdjusters.previous(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_previous() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(false); i++) {
                LocalDate date = date(2007, month, i);

                for (DayOfWeek dow : DayOfWeek.values()) {
                    LocalDate test = (LocalDate) TemporalAdjusters.previous(dow).adjustInto(date);

                    Assertions.assertSame(test.getDayOfWeek(), dow, date + " " + test);

                    if (test.getYear() == 2007) {
                        int dayDiff = test.getDayOfYear() - date.getDayOfYear();
                        Assertions.assertTrue(dayDiff < 0 && dayDiff > -8, dayDiff + " " + test);
                    } else {
                        Assertions.assertSame(month, Month.JANUARY);
                        Assertions.assertTrue(date.getDayOfMonth() < 8);
                        ValueAssertions.assertValueEquals(test.getYear(), 2006);
                        Assertions.assertSame(test.getMonth(), Month.DECEMBER);
                        Assertions.assertTrue(test.getDayOfMonth() > 24);
                    }
                }
            }
        }
    }

    //-----------------------------------------------------------------------
    // previousOrSame()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_previousOrCurrent() {
        Assertions.assertNotNull(TemporalAdjusters.previousOrSame(MONDAY));
    }

    @org.junit.jupiter.api.Test
    public void factory_previousOrCurrent_nullDayOfWeek() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TemporalAdjusters.previousOrSame(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_previousOrCurrent() {
        for (Month month : Month.values()) {
            for (int i = 1; i <= month.length(false); i++) {
                LocalDate date = date(2007, month, i);

                for (DayOfWeek dow : DayOfWeek.values()) {
                    LocalDate test = (LocalDate) TemporalAdjusters.previousOrSame(dow).adjustInto(date);

                    Assertions.assertSame(test.getDayOfWeek(), dow);

                    if (test.getYear() == 2007) {
                        int dayDiff = test.getDayOfYear() - date.getDayOfYear();
                        Assertions.assertTrue(dayDiff <= 0 && dayDiff > -7);
                        ValueAssertions.assertValueEquals(date.equals(test), date.getDayOfWeek() == dow);
                    } else {
                        Assertions.assertFalse(date.getDayOfWeek() == dow);
                        Assertions.assertSame(month, Month.JANUARY);
                        Assertions.assertTrue(date.getDayOfMonth() < 7);
                        ValueAssertions.assertValueEquals(test.getYear(), 2006);
                        Assertions.assertSame(test.getMonth(), Month.DECEMBER);
                        Assertions.assertTrue(test.getDayOfMonth() > 25);
                    }
                }
            }
        }
    }

    private LocalDate date(int year, Month month, int day) {
        return LocalDate.of(year, month, day);
    }

    private LocalDate date(int year, int month, int day) {
        return LocalDate.of(year, month, day);
    }

}
