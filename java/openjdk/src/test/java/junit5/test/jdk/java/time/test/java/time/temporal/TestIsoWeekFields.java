/*
 * Copyright (c) 2014, 2022, Oracle and/or its affiliates. All rights reserved.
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
package test.java.time.temporal;

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import static java.time.temporal.ChronoField.DAY_OF_WEEK;

import java.time.DayOfWeek;
import java.time.LocalDate;
import java.time.LocalTime;
import java.time.MonthDay;
import java.time.OffsetDateTime;
import java.time.Year;
import java.time.chrono.HijrahDate;
import java.time.chrono.ThaiBuddhistDate;
import java.time.temporal.ChronoUnit;
import java.time.temporal.IsoFields;
import java.time.temporal.TemporalField;
import java.time.temporal.ValueRange;
import java.time.temporal.WeekFields;




/**
 * Test.
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)

public class TestIsoWeekFields {

    
    Object[][] data_Fields() {
        return new Object[][] {
                {IsoFields.WEEK_OF_WEEK_BASED_YEAR, IsoFields.WEEK_BASED_YEAR},
                {WeekFields.ISO.weekOfWeekBasedYear(), WeekFields.ISO.weekBasedYear()},
        };
    }

    //-----------------------------------------------------------------------
    // WEEK_OF_WEEK_BASED_YEAR
    //-----------------------------------------------------------------------
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_WOWBY_basics(TemporalField weekField, TemporalField yearField) {
        ValueAssertions.assertValueEquals(weekField.isDateBased(), true);
        ValueAssertions.assertValueEquals(weekField.isTimeBased(), false);
        ValueAssertions.assertValueEquals(weekField.getBaseUnit(), ChronoUnit.WEEKS);
        ValueAssertions.assertValueEquals(weekField.getRangeUnit(), IsoFields.WEEK_BASED_YEARS);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_WOWBY_isSupportedBy(TemporalField weekField, TemporalField yearField) {
        ValueAssertions.assertValueEquals(weekField.isSupportedBy(LocalTime.NOON), false);
        ValueAssertions.assertValueEquals(weekField.isSupportedBy(MonthDay.of(2, 1)), false);
        ValueAssertions.assertValueEquals(weekField.isSupportedBy(LocalDate.MIN), true);
        ValueAssertions.assertValueEquals(weekField.isSupportedBy(OffsetDateTime.MAX), true);
        ValueAssertions.assertValueEquals(weekField.isSupportedBy(ThaiBuddhistDate.now()), true);
    }

    @org.junit.jupiter.api.Test
    public void test_WOWBY_isSupportedBy_fieldsDiffer() {
        ValueAssertions.assertValueEquals(IsoFields.WEEK_OF_WEEK_BASED_YEAR.isSupportedBy(HijrahDate.now()), false);
        ValueAssertions.assertValueEquals(WeekFields.ISO.weekOfWeekBasedYear().isSupportedBy(HijrahDate.now()), true);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_WOWBY_range(TemporalField weekField, TemporalField yearField) {
        ValueAssertions.assertValueEquals(weekField.range(), ValueRange.of(1, 52, 53));
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_WOWBY_rangeRefinedBy(TemporalField weekField, TemporalField yearField) {
        ValueAssertions.assertValueEquals(weekField.rangeRefinedBy(LocalDate.of(2012, 12, 31)), ValueRange.of(1, 52));
        ValueAssertions.assertValueEquals(weekField.rangeRefinedBy(LocalDate.of(2013, 12, 29)), ValueRange.of(1, 52));
        ValueAssertions.assertValueEquals(weekField.rangeRefinedBy(LocalDate.of(2013, 12, 30)), ValueRange.of(1, 52));
        ValueAssertions.assertValueEquals(weekField.rangeRefinedBy(LocalDate.of(2014, 12, 28)), ValueRange.of(1, 52));
        ValueAssertions.assertValueEquals(weekField.rangeRefinedBy(LocalDate.of(2014, 12, 29)), ValueRange.of(1, 53));
        ValueAssertions.assertValueEquals(weekField.rangeRefinedBy(LocalDate.of(2016, 1, 3)), ValueRange.of(1, 53));
        ValueAssertions.assertValueEquals(weekField.rangeRefinedBy(LocalDate.of(2016, 1, 4)), ValueRange.of(1, 52));
    }

    //-----------------------------------------------------------------------
    // WEEK_BASED_YEAR
    //-----------------------------------------------------------------------
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_WBY_basics(TemporalField weekField, TemporalField yearField) {
        ValueAssertions.assertValueEquals(yearField.isDateBased(), true);
        ValueAssertions.assertValueEquals(yearField.isTimeBased(), false);
        ValueAssertions.assertValueEquals(yearField.getBaseUnit(), IsoFields.WEEK_BASED_YEARS);
        ValueAssertions.assertValueEquals(yearField.getRangeUnit(), ChronoUnit.FOREVER);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_WBY_isSupportedBy(TemporalField weekField, TemporalField yearField) {
        ValueAssertions.assertValueEquals(yearField.isSupportedBy(LocalTime.NOON), false);
        ValueAssertions.assertValueEquals(yearField.isSupportedBy(MonthDay.of(2, 1)), false);
        ValueAssertions.assertValueEquals(yearField.isSupportedBy(LocalDate.MIN), true);
        ValueAssertions.assertValueEquals(yearField.isSupportedBy(OffsetDateTime.MAX), true);
        ValueAssertions.assertValueEquals(yearField.isSupportedBy(ThaiBuddhistDate.now()), true);
    }

    @org.junit.jupiter.api.Test
    public void test_WBY_isSupportedBy_ISO() {
        ValueAssertions.assertValueEquals(IsoFields.WEEK_BASED_YEAR.isSupportedBy(HijrahDate.now()), false);
    }

    @org.junit.jupiter.api.Test
    public void test_Unit_isSupportedBy_ISO() {
        ValueAssertions.assertValueEquals(IsoFields.WEEK_BASED_YEARS.isSupportedBy(LocalDate.now()), true);
        ValueAssertions.assertValueEquals(IsoFields.WEEK_BASED_YEARS.isSupportedBy(ThaiBuddhistDate.now()), true);
        ValueAssertions.assertValueEquals(IsoFields.WEEK_BASED_YEARS.isSupportedBy(HijrahDate.now()), false);
        ValueAssertions.assertValueEquals(IsoFields.QUARTER_YEARS.isSupportedBy(LocalDate.now()), true);
        ValueAssertions.assertValueEquals(IsoFields.QUARTER_YEARS.isSupportedBy(ThaiBuddhistDate.now()), true);
        ValueAssertions.assertValueEquals(IsoFields.QUARTER_YEARS.isSupportedBy(HijrahDate.now()), false);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_WBY_range(TemporalField weekField, TemporalField yearField) {
        ValueAssertions.assertValueEquals(yearField.range(), ValueRange.of(Year.MIN_VALUE, Year.MAX_VALUE));
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_WBY_rangeRefinedBy(TemporalField weekField, TemporalField yearField) {
        ValueAssertions.assertValueEquals(yearField.rangeRefinedBy(LocalDate.of(2012, 12, 31)), ValueRange.of(Year.MIN_VALUE, Year.MAX_VALUE));
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_getFrom(TemporalField weekField, TemporalField yearField) {
        // tests every day from 2011 to 2016 inclusive
        LocalDate date = LocalDate.of(2011, 1, 3);
        int wby = 2011;
        int week = 1;
        int dow = 1;
        for (int i = 1; i <= ((52 + 52 + 52 + 52 + 53 + 52) * 7); i++) {
            ValueAssertions.assertValueEquals(yearField.getFrom(date), wby);
            ValueAssertions.assertValueEquals(weekField.getFrom(date), week);
            ValueAssertions.assertValueEquals(DAY_OF_WEEK.getFrom(date), dow);
            if (dow == 7) {
                dow = 1;
                week++;
            } else {
                dow++;
            }
            if (week > wbyLen(wby)) {
                week = 1;
                wby++;
            }
            date = date.plusDays(1);
        }
        ValueAssertions.assertValueEquals(yearField.getFrom(date), 2017);
        ValueAssertions.assertValueEquals(weekField.getFrom(date), 1);
        ValueAssertions.assertValueEquals(DAY_OF_WEEK.getFrom(date), 1);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_adjustInto_dow(TemporalField weekField, TemporalField yearField) {
        // tests every day from 2012 to 2016 inclusive
        LocalDate date = LocalDate.of(2012, 1, 2);
        int wby = 2012;
        int week = 1;
        int dow = 1;
        for (int i = 1; i <= ((52 + 52 + 52 + 53 + 52) * 7); i++) {
            for (int j = 1; j <= 7; j++) {
                LocalDate adjusted = DAY_OF_WEEK.adjustInto(date, j);
                ValueAssertions.assertValueEquals(adjusted.get(DAY_OF_WEEK), j);
                ValueAssertions.assertValueEquals(adjusted.get(weekField), week);
                ValueAssertions.assertValueEquals(adjusted.get(yearField), wby);
            }
            if (dow == 7) {
                dow = 1;
                week++;
            } else {
                dow++;
            }
            if (week > wbyLen(wby)) {
                week = 1;
                wby++;
            }
            date = date.plusDays(1);
        }
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_adjustInto_week(TemporalField weekField, TemporalField yearField) {
        // tests every day from 2012 to 2016 inclusive
        LocalDate date = LocalDate.of(2012, 1, 2);
        int wby = 2012;
        int week = 1;
        int dow = 1;
        for (int i = 1; i <= ((52 + 52 + 52 + 53 + 52) * 7); i++) {
            int weeksInYear = (wby == 2015 ? 53 : 52);
            for (int j = 1; j <= weeksInYear; j++) {
                LocalDate adjusted = weekField.adjustInto(date, j);
                ValueAssertions.assertValueEquals(adjusted.get(weekField), j);
                ValueAssertions.assertValueEquals(adjusted.get(DAY_OF_WEEK), dow);
                ValueAssertions.assertValueEquals(adjusted.get(yearField), wby);
            }
            if (dow == 7) {
                dow = 1;
                week++;
            } else {
                dow++;
            }
            if (week > wbyLen(wby)) {
                week = 1;
                wby++;
            }
            date = date.plusDays(1);
        }
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_adjustInto_wby(TemporalField weekField, TemporalField yearField) {
        // tests every day from 2012 to 2016 inclusive
        LocalDate date = LocalDate.of(2012, 1, 2);
        int wby = 2012;
        int week = 1;
        int dow = 1;
        for (int i = 1; i <= ((52 + 52 + 52 + 53 + 52) * 7); i++) {
            for (int j = 2004; j <= 2015; j++) {
                LocalDate adjusted = yearField.adjustInto(date, j);
                ValueAssertions.assertValueEquals(adjusted.get(yearField), j);
                ValueAssertions.assertValueEquals(adjusted.get(DAY_OF_WEEK), dow);
                ValueAssertions.assertValueEquals(adjusted.get(weekField), (week == 53 && wbyLen(j) == 52 ? 52 : week), "" + date + " " + adjusted);
            }
            if (dow == 7) {
                dow = 1;
                week++;
            } else {
                dow++;
            }
            if (week > wbyLen(wby)) {
                week = 1;
                wby++;
            }
            date = date.plusDays(1);
        }
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_Fields")
    public void test_addTo_weekBasedYears(TemporalField weekField, TemporalField yearField) {
        // tests every day from 2012 to 2016 inclusive
        LocalDate date = LocalDate.of(2012, 1, 2);
        int wby = 2012;
        int week = 1;
        int dow = 1;
        for (int i = 1; i <= ((52 + 52 + 52 + 53 + 52) * 7); i++) {
            for (int j = -5; j <= 5; j++) {
                LocalDate adjusted = IsoFields.WEEK_BASED_YEARS.addTo(date, j);
                ValueAssertions.assertValueEquals(adjusted.get(yearField), wby + j);
                ValueAssertions.assertValueEquals(adjusted.get(DAY_OF_WEEK), dow);
                ValueAssertions.assertValueEquals(adjusted.get(weekField), (week == 53 && wbyLen(wby + j) == 52 ? 52 : week), "" + date + " " + adjusted);
            }
            if (dow == 7) {
                dow = 1;
                week++;
            } else {
                dow++;
            }
            if (week > wbyLen(wby)) {
                week = 1;
                wby++;
            }
            date = date.plusDays(1);
        }
    }

    @org.junit.jupiter.api.Test
    public void test_ISOSingleton() {
        Assertions.assertTrue(WeekFields.ISO == WeekFields.of(DayOfWeek.MONDAY, 4));
    }

    private int wbyLen(int wby) {
        return (wby == 2004 || wby == 2009 || wby == 2015 || wby == 2020 ? 53 : 52);
    }

}
