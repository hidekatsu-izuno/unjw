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
import static java.time.temporal.ChronoField.ERA;
import static java.time.temporal.ChronoField.MONTH_OF_YEAR;
import static java.time.temporal.ChronoField.PROLEPTIC_MONTH;
import static java.time.temporal.ChronoField.YEAR;
import static java.time.temporal.ChronoField.YEAR_OF_ERA;
import static java.time.temporal.ChronoUnit.CENTURIES;
import static java.time.temporal.ChronoUnit.DAYS;
import static java.time.temporal.ChronoUnit.DECADES;
import static java.time.temporal.ChronoUnit.HOURS;
import static java.time.temporal.ChronoUnit.MILLENNIA;
import static java.time.temporal.ChronoUnit.MONTHS;
import static java.time.temporal.ChronoUnit.YEARS;

import java.io.ByteArrayOutputStream;
import java.io.DataOutputStream;
import java.io.IOException;
import java.time.Clock;
import java.time.DateTimeException;
import java.time.Duration;
import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.Month;
import java.time.Period;
import java.time.Year;
import java.time.YearMonth;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.time.chrono.IsoChronology;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeParseException;
import java.time.temporal.ChronoField;
import java.time.temporal.ChronoUnit;
import java.time.temporal.JulianFields;
import java.time.temporal.TemporalAccessor;
import java.time.temporal.TemporalAmount;
import java.time.temporal.TemporalField;
import java.time.temporal.TemporalQueries;
import java.time.temporal.TemporalQuery;
import java.time.temporal.TemporalUnit;
import java.time.temporal.UnsupportedTemporalTypeException;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;





/**
 * Test YearMonth.
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)

public class TCKYearMonth extends AbstractDateTimeTest {

    private YearMonth TEST_2008_06;

    @org.junit.jupiter.api.BeforeEach
    public void setUp() {
        TEST_2008_06 = YearMonth.of(2008, 6);
    }

    //-----------------------------------------------------------------------
    @Override
    protected List<TemporalAccessor> samples() {
        TemporalAccessor[] array = {TEST_2008_06, };
        return Arrays.asList(array);
    }

    @Override
    protected List<TemporalField> validFields() {
        TemporalField[] array = {
            MONTH_OF_YEAR,
            PROLEPTIC_MONTH,
            YEAR_OF_ERA,
            YEAR,
            ERA,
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
    void check(YearMonth test, int y, int m) {
        ValueAssertions.assertValueEquals(test.getYear(), y);
        ValueAssertions.assertValueEquals(test.getMonth().getValue(), m);
    }

    //-----------------------------------------------------------------------
    // now()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void now() {
        YearMonth expected = YearMonth.now(Clock.systemDefaultZone());
        YearMonth test = YearMonth.now();
        for (int i = 0; i < 100; i++) {
            if (expected.equals(test)) {
                return;
            }
            expected = YearMonth.now(Clock.systemDefaultZone());
            test = YearMonth.now();
        }
        ValueAssertions.assertValueEquals(test, expected);
    }

    //-----------------------------------------------------------------------
    // now(ZoneId)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void now_ZoneId_nullZoneId() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            YearMonth.now((ZoneId) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void now_ZoneId() {
        ZoneId zone = ZoneId.of("UTC+01:02:03");
        YearMonth expected = YearMonth.now(Clock.system(zone));
        YearMonth test = YearMonth.now(zone);
        for (int i = 0; i < 100; i++) {
            if (expected.equals(test)) {
                return;
            }
            expected = YearMonth.now(Clock.system(zone));
            test = YearMonth.now(zone);
        }
        ValueAssertions.assertValueEquals(test, expected);
    }

    //-----------------------------------------------------------------------
    // now(Clock)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void now_Clock() {
        Instant instant = LocalDateTime.of(2010, 12, 31, 0, 0).toInstant(ZoneOffset.UTC);
        Clock clock = Clock.fixed(instant, ZoneOffset.UTC);
        YearMonth test = YearMonth.now(clock);
        ValueAssertions.assertValueEquals(test.getYear(), 2010);
        ValueAssertions.assertValueEquals(test.getMonth(), Month.DECEMBER);
    }

    @org.junit.jupiter.api.Test
    public void now_Clock_nullClock() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            YearMonth.now((Clock) null);
        });
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_intsMonth() {
        YearMonth test = YearMonth.of(2008, Month.FEBRUARY);
        check(test, 2008, 2);
    }

    @org.junit.jupiter.api.Test
    public void test_factory_intsMonth_yearTooLow() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth.of(Year.MIN_VALUE - 1, Month.JANUARY);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_factory_intsMonth_dayTooHigh() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth.of(Year.MAX_VALUE + 1, Month.JANUARY);
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_intsMonth_nullMonth() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            YearMonth.of(2008, null);
        });
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_ints() {
        YearMonth test = YearMonth.of(2008, 2);
        check(test, 2008, 2);
    }

    @org.junit.jupiter.api.Test
    public void test_factory_ints_yearTooLow() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth.of(Year.MIN_VALUE - 1, 2);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_factory_ints_dayTooHigh() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth.of(Year.MAX_VALUE + 1, 2);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_factory_ints_monthTooLow() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth.of(2008, 0);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_factory_ints_monthTooHigh() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth.of(2008, 13);
        });
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_from_TemporalAccessor() {
        ValueAssertions.assertValueEquals(YearMonth.from(LocalDate.of(2007, 7, 15)), YearMonth.of(2007, 7));
    }

    @org.junit.jupiter.api.Test
    public void test_from_TemporalAccessor_invalid_noDerive() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth.from(LocalTime.of(12, 30));
        });
    }

    @org.junit.jupiter.api.Test
    public void test_from_TemporalAccessor_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            YearMonth.from((TemporalAccessor) null);
        });
    }

    //-----------------------------------------------------------------------
    // parse()
    //-----------------------------------------------------------------------
    
    Object[][] provider_goodParseData() {
        return new Object[][] {
                {"0000-01", YearMonth.of(0, 1)},
                {"0000-12", YearMonth.of(0, 12)},
                {"9999-12", YearMonth.of(9999, 12)},
                {"2000-01", YearMonth.of(2000, 1)},
                {"2000-02", YearMonth.of(2000, 2)},
                {"2000-03", YearMonth.of(2000, 3)},
                {"2000-04", YearMonth.of(2000, 4)},
                {"2000-05", YearMonth.of(2000, 5)},
                {"2000-06", YearMonth.of(2000, 6)},
                {"2000-07", YearMonth.of(2000, 7)},
                {"2000-08", YearMonth.of(2000, 8)},
                {"2000-09", YearMonth.of(2000, 9)},
                {"2000-10", YearMonth.of(2000, 10)},
                {"2000-11", YearMonth.of(2000, 11)},
                {"2000-12", YearMonth.of(2000, 12)},

                {"+12345678-03", YearMonth.of(12345678, 3)},
                {"+123456-03", YearMonth.of(123456, 3)},
                {"0000-03", YearMonth.of(0, 3)},
                {"-1234-03", YearMonth.of(-1234, 3)},
                {"-12345678-03", YearMonth.of(-12345678, 3)},

                {"+" + Year.MAX_VALUE + "-03", YearMonth.of(Year.MAX_VALUE, 3)},
                {Year.MIN_VALUE + "-03", YearMonth.of(Year.MIN_VALUE, 3)},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_goodParseData")
    public void factory_parse_success(String text, YearMonth expected) {
        YearMonth yearMonth = YearMonth.parse(text);
        ValueAssertions.assertValueEquals(yearMonth, expected);
    }

    //-----------------------------------------------------------------------
    
    Object[][] provider_badParseData() {
        return new Object[][] {
                {"", 0},
                {"-00", 1},
                {"--01-0", 1},
                {"A01-3", 0},
                {"200-01", 0},
                {"2009/12", 4},

                {"-0000-10", 0},
                {"-12345678901-10", 11},
                {"+1-10", 1},
                {"+12-10", 1},
                {"+123-10", 1},
                {"+1234-10", 0},
                {"12345-10", 0},
                {"+12345678901-10", 11},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_badParseData")
    public void factory_parse_fail(String text, int pos) {
        Assertions.assertThrows(DateTimeParseException.class, () -> {
            try {
                YearMonth.parse(text);
                Assertions.fail(String.format("Parse should have failed for %s at position %d", text, pos));
            } catch (DateTimeParseException ex) {
                ValueAssertions.assertValueEquals(ex.getParsedString(), text);
                ValueAssertions.assertValueEquals(ex.getErrorIndex(), pos);
                throw ex;
            }
        });
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_parse_illegalValue_Month() {
        Assertions.assertThrows(DateTimeParseException.class, () -> {
            YearMonth.parse("2008-13");
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_parse_nullText() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            YearMonth.parse(null);
        });
    }

    //-----------------------------------------------------------------------
    // parse(DateTimeFormatter)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_parse_formatter() {
        DateTimeFormatter f = DateTimeFormatter.ofPattern("y M");
        YearMonth test = YearMonth.parse("2010 12", f);
        ValueAssertions.assertValueEquals(test, YearMonth.of(2010, 12));
    }

    @org.junit.jupiter.api.Test
    public void factory_parse_formatter_nullText() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            DateTimeFormatter f = DateTimeFormatter.ofPattern("y M");
            YearMonth.parse((String) null, f);
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_parse_formatter_nullFormatter() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            YearMonth.parse("ANY", null);
        });
    }

    //-----------------------------------------------------------------------
    // isSupported(TemporalField)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_isSupported_TemporalField() {
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported((TemporalField) null), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.NANO_OF_SECOND), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.NANO_OF_DAY), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.MICRO_OF_SECOND), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.MICRO_OF_DAY), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.MILLI_OF_SECOND), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.MILLI_OF_DAY), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.SECOND_OF_MINUTE), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.SECOND_OF_DAY), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.MINUTE_OF_HOUR), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.MINUTE_OF_DAY), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.HOUR_OF_AMPM), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.CLOCK_HOUR_OF_AMPM), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.HOUR_OF_DAY), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.CLOCK_HOUR_OF_DAY), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.AMPM_OF_DAY), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.DAY_OF_WEEK), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.ALIGNED_DAY_OF_WEEK_IN_MONTH), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.ALIGNED_DAY_OF_WEEK_IN_YEAR), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.DAY_OF_MONTH), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.DAY_OF_YEAR), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.EPOCH_DAY), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.ALIGNED_WEEK_OF_MONTH), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.ALIGNED_WEEK_OF_YEAR), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.MONTH_OF_YEAR), true);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.PROLEPTIC_MONTH), true);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.YEAR), true);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.YEAR_OF_ERA), true);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.ERA), true);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.INSTANT_SECONDS), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoField.OFFSET_SECONDS), false);
    }

    //-----------------------------------------------------------------------
    // isSupported(TemporalUnit)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_isSupported_TemporalUnit() {
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported((TemporalUnit) null), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.NANOS), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.MICROS), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.MILLIS), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.SECONDS), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.MINUTES), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.HOURS), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.HALF_DAYS), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.DAYS), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.WEEKS), false);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.MONTHS), true);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.YEARS), true);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.DECADES), true);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.CENTURIES), true);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.MILLENNIA), true);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.ERAS), true);
        ValueAssertions.assertValueEquals(TEST_2008_06.isSupported(ChronoUnit.FOREVER), false);
    }

    //-----------------------------------------------------------------------
    // get(TemporalField)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_get_TemporalField() {
        ValueAssertions.assertValueEquals(TEST_2008_06.get(YEAR), 2008);
        ValueAssertions.assertValueEquals(TEST_2008_06.get(MONTH_OF_YEAR), 6);
        ValueAssertions.assertValueEquals(TEST_2008_06.get(YEAR_OF_ERA), 2008);
        ValueAssertions.assertValueEquals(TEST_2008_06.get(ERA), 1);
    }

    @org.junit.jupiter.api.Test
    public void test_getLong_TemporalField() {
        ValueAssertions.assertValueEquals(TEST_2008_06.getLong(YEAR), 2008);
        ValueAssertions.assertValueEquals(TEST_2008_06.getLong(MONTH_OF_YEAR), 6);
        ValueAssertions.assertValueEquals(TEST_2008_06.getLong(YEAR_OF_ERA), 2008);
        ValueAssertions.assertValueEquals(TEST_2008_06.getLong(ERA), 1);
        ValueAssertions.assertValueEquals(TEST_2008_06.getLong(PROLEPTIC_MONTH), 2008 * 12 + 6 - 1);
    }

    //-----------------------------------------------------------------------
    // query(TemporalQuery)
    //-----------------------------------------------------------------------
    
    Object[][] data_query() {
        return new Object[][] {
                {TEST_2008_06, TemporalQueries.chronology(), IsoChronology.INSTANCE},
                {TEST_2008_06, TemporalQueries.zoneId(), null},
                {TEST_2008_06, TemporalQueries.precision(), ChronoUnit.MONTHS},
                {TEST_2008_06, TemporalQueries.zone(), null},
                {TEST_2008_06, TemporalQueries.offset(), null},
                {TEST_2008_06, TemporalQueries.localDate(), null},
                {TEST_2008_06, TemporalQueries.localTime(), null},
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
            TEST_2008_06.query(null);
        });
    }

    //-----------------------------------------------------------------------
    // get*()
    //-----------------------------------------------------------------------
    
    Object[][] provider_sampleDates() {
        return new Object[][] {
            {2008, 1},
            {2008, 2},
            {-1, 3},
            {0, 12},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleDates")
    public void test_get(int y, int m) {
        YearMonth a = YearMonth.of(y, m);
        ValueAssertions.assertValueEquals(a.getYear(), y);
        ValueAssertions.assertValueEquals(a.getMonth(), Month.of(m));
        ValueAssertions.assertValueEquals(a.getMonthValue(), m);
    }

    //-----------------------------------------------------------------------
    // with(Year)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_with_Year() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.with(Year.of(2000)), YearMonth.of(2000, 6));
    }

    @org.junit.jupiter.api.Test
    public void test_with_Year_noChange_equal() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.with(Year.of(2008)), test);
    }

    @org.junit.jupiter.api.Test
    public void test_with_Year_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            YearMonth test = YearMonth.of(2008, 6);
            test.with((Year) null);
        });
    }

    //-----------------------------------------------------------------------
    // with(Month)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_with_Month() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.with(Month.JANUARY), YearMonth.of(2008, 1));
    }

    @org.junit.jupiter.api.Test
    public void test_with_Month_noChange_equal() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.with(Month.JUNE), test);
    }

    @org.junit.jupiter.api.Test
    public void test_with_Month_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            YearMonth test = YearMonth.of(2008, 6);
            test.with((Month) null);
        });
    }

    //-----------------------------------------------------------------------
    // withYear()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_withYear() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.withYear(1999), YearMonth.of(1999, 6));
    }

    @org.junit.jupiter.api.Test
    public void test_withYear_int_noChange_equal() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.withYear(2008), test);
    }

    @org.junit.jupiter.api.Test
    public void test_withYear_tooLow() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(2008, 6);
            test.withYear(Year.MIN_VALUE - 1);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_withYear_tooHigh() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(2008, 6);
            test.withYear(Year.MAX_VALUE + 1);
        });
    }

    //-----------------------------------------------------------------------
    // withMonth()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_withMonth() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.withMonth(1), YearMonth.of(2008, 1));
    }

    @org.junit.jupiter.api.Test
    public void test_withMonth_int_noChange_equal() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.withMonth(6), test);
    }

    @org.junit.jupiter.api.Test
    public void test_withMonth_tooLow() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(2008, 6);
            test.withMonth(0);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_withMonth_tooHigh() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(2008, 6);
            test.withMonth(13);
        });
    }

    //-----------------------------------------------------------------------
    // plusYears()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_plusYears_long() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.plusYears(1), YearMonth.of(2009, 6));
    }

    @org.junit.jupiter.api.Test
    public void test_plusYears_long_noChange_equal() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.plusYears(0), test);
    }

    @org.junit.jupiter.api.Test
    public void test_plusYears_long_negative() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.plusYears(-1), YearMonth.of(2007, 6));
    }

    @org.junit.jupiter.api.Test
    public void test_plusYears_long_big() {
        YearMonth test = YearMonth.of(-40, 6);
        ValueAssertions.assertValueEquals(test.plusYears(20L + Year.MAX_VALUE), YearMonth.of((int) (-40L + 20L + Year.MAX_VALUE), 6));
    }

    @org.junit.jupiter.api.Test
    public void test_plusYears_long_invalidTooLarge() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MAX_VALUE, 6);
            test.plusYears(1);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_plusYears_long_invalidTooLargeMaxAddMax() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MAX_VALUE, 12);
            test.plusYears(Long.MAX_VALUE);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_plusYears_long_invalidTooLargeMaxAddMin() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MAX_VALUE, 12);
            test.plusYears(Long.MIN_VALUE);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_plusYears_long_invalidTooSmall() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MIN_VALUE, 6);
            test.plusYears(-1);
        });
    }

    //-----------------------------------------------------------------------
    // plusMonths()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_plusMonths_long() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.plusMonths(1), YearMonth.of(2008, 7));
    }

    @org.junit.jupiter.api.Test
    public void test_plusMonths_long_noChange_equal() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.plusMonths(0), test);
    }

    @org.junit.jupiter.api.Test
    public void test_plusMonths_long_overYears() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.plusMonths(7), YearMonth.of(2009, 1));
    }

    @org.junit.jupiter.api.Test
    public void test_plusMonths_long_negative() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.plusMonths(-1), YearMonth.of(2008, 5));
    }

    @org.junit.jupiter.api.Test
    public void test_plusMonths_long_negativeOverYear() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.plusMonths(-6), YearMonth.of(2007, 12));
    }

    @org.junit.jupiter.api.Test
    public void test_plusMonths_long_big() {
        YearMonth test = YearMonth.of(-40, 6);
        long months = 20L + Integer.MAX_VALUE;
        ValueAssertions.assertValueEquals(test.plusMonths(months), YearMonth.of((int) (-40L + months / 12), 6 + (int) (months % 12)));
    }

    @org.junit.jupiter.api.Test
    public void test_plusMonths_long_invalidTooLarge() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MAX_VALUE, 12);
            test.plusMonths(1);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_plusMonths_long_invalidTooLargeMaxAddMax() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MAX_VALUE, 12);
            test.plusMonths(Long.MAX_VALUE);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_plusMonths_long_invalidTooLargeMaxAddMin() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MAX_VALUE, 12);
            test.plusMonths(Long.MIN_VALUE);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_plusMonths_long_invalidTooSmall() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MIN_VALUE, 1);
            test.plusMonths(-1);
        });
    }

    //-----------------------------------------------------------------------
    // plus(long, TemporalUnit)
    //-----------------------------------------------------------------------
    
    Object[][] data_plus_long_TemporalUnit() {
        return new Object[][] {
            {YearMonth.of(1, 10), 1, ChronoUnit.YEARS, YearMonth.of(2, 10), null},
            {YearMonth.of(1, 10), -12, ChronoUnit.YEARS, YearMonth.of(-11, 10), null},
            {YearMonth.of(1, 10), 0, ChronoUnit.YEARS, YearMonth.of(1, 10), null},
            {YearMonth.of(999999999, 12), 0, ChronoUnit.YEARS, YearMonth.of(999999999, 12), null},
            {YearMonth.of(-999999999, 1), 0, ChronoUnit.YEARS, YearMonth.of(-999999999, 1), null},
            {YearMonth.of(0, 1), -999999999, ChronoUnit.YEARS, YearMonth.of(-999999999, 1), null},
            {YearMonth.of(0, 12), 999999999, ChronoUnit.YEARS, YearMonth.of(999999999, 12), null},

            {YearMonth.of(1, 10), 1, ChronoUnit.MONTHS, YearMonth.of(1, 11), null},
            {YearMonth.of(1, 10), -12, ChronoUnit.MONTHS, YearMonth.of(0, 10), null},
            {YearMonth.of(1, 10), 0, ChronoUnit.MONTHS, YearMonth.of(1, 10), null},
            {YearMonth.of(999999999, 12), 0, ChronoUnit.MONTHS, YearMonth.of(999999999, 12), null},
            {YearMonth.of(-999999999, 1), 0, ChronoUnit.MONTHS, YearMonth.of(-999999999, 1), null},
            {YearMonth.of(-999999999, 2), -1, ChronoUnit.MONTHS, YearMonth.of(-999999999, 1), null},
            {YearMonth.of(999999999, 3), 9, ChronoUnit.MONTHS, YearMonth.of(999999999, 12), null},

            {YearMonth.of(-1, 10), 1, ChronoUnit.ERAS, YearMonth.of(2, 10), null},
            {YearMonth.of(5, 10), 1, ChronoUnit.CENTURIES, YearMonth.of(105, 10), null},
            {YearMonth.of(5, 10), 1, ChronoUnit.DECADES, YearMonth.of(15, 10), null},

            {YearMonth.of(999999999, 12), 1, ChronoUnit.MONTHS, null, DateTimeException.class},
            {YearMonth.of(-999999999, 1), -1, ChronoUnit.MONTHS, null, DateTimeException.class},

            {YearMonth.of(1, 1), 0, ChronoUnit.DAYS, null, DateTimeException.class},
            {YearMonth.of(1, 1), 0, ChronoUnit.WEEKS, null, DateTimeException.class},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_plus_long_TemporalUnit")
    public void test_plus_long_TemporalUnit(YearMonth base, long amount, TemporalUnit unit, YearMonth expectedYearMonth, Class<?> expectedEx) {
        if (expectedEx == null) {
            ValueAssertions.assertValueEquals(base.plus(amount, unit), expectedYearMonth);
        } else {
            try {
                YearMonth result = base.plus(amount, unit);
                Assertions.fail();
            } catch (Exception ex) {
                Assertions.assertTrue(expectedEx.isInstance(ex));
            }
        }
    }

    //-----------------------------------------------------------------------
    // plus(TemporalAmount)
    //-----------------------------------------------------------------------
    
    Object[][] data_plus_TemporalAmount() {
        return new Object[][] {
            {YearMonth.of(1, 1), Period.ofYears(1), YearMonth.of(2, 1), null},
            {YearMonth.of(1, 1), Period.ofYears(-12), YearMonth.of(-11, 1), null},
            {YearMonth.of(1, 1), Period.ofYears(0), YearMonth.of(1, 1), null},
            {YearMonth.of(999999999, 12), Period.ofYears(0), YearMonth.of(999999999, 12), null},
            {YearMonth.of(-999999999, 1), Period.ofYears(0), YearMonth.of(-999999999, 1), null},
            {YearMonth.of(0, 1), Period.ofYears(-999999999), YearMonth.of(-999999999, 1), null},
            {YearMonth.of(0, 12), Period.ofYears(999999999), YearMonth.of(999999999, 12), null},

            {YearMonth.of(1, 1), Period.ofMonths(1), YearMonth.of(1, 2), null},
            {YearMonth.of(1, 1), Period.ofMonths(-12), YearMonth.of(0, 1), null},
            {YearMonth.of(1, 1), Period.ofMonths(121), YearMonth.of(11, 2), null},
            {YearMonth.of(1, 1), Period.ofMonths(0), YearMonth.of(1, 1), null},
            {YearMonth.of(999999999, 12), Period.ofMonths(0), YearMonth.of(999999999, 12), null},
            {YearMonth.of(-999999999, 1), Period.ofMonths(0), YearMonth.of(-999999999, 1), null},
            {YearMonth.of(-999999999, 2), Period.ofMonths(-1), YearMonth.of(-999999999, 1), null},
            {YearMonth.of(999999999, 11), Period.ofMonths(1), YearMonth.of(999999999, 12), null},

            {YearMonth.of(1, 1), Period.ofYears(1).withMonths(2), YearMonth.of(2, 3), null},
            {YearMonth.of(1, 1), Period.ofYears(-12).withMonths(-1), YearMonth.of(-12, 12), null},

            {YearMonth.of(1, 1), Period.ofMonths(2).withYears(1), YearMonth.of(2, 3), null},
            {YearMonth.of(1, 1), Period.ofMonths(-1).withYears(-12), YearMonth.of(-12, 12), null},

            {YearMonth.of(1, 1), Period.ofDays(365), null, DateTimeException.class},
            {YearMonth.of(1, 1), Duration.ofDays(365), null, DateTimeException.class},
            {YearMonth.of(1, 1), Duration.ofHours(365*24), null, DateTimeException.class},
            {YearMonth.of(1, 1), Duration.ofMinutes(365*24*60), null, DateTimeException.class},
            {YearMonth.of(1, 1), Duration.ofSeconds(365*24*3600), null, DateTimeException.class},
            {YearMonth.of(1, 1), Duration.ofNanos(365*24*3600*1000000000), null, DateTimeException.class},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_plus_TemporalAmount")
    public void test_plus_TemporalAmount(YearMonth base, TemporalAmount temporalAmount, YearMonth expectedYearMonth, Class<?> expectedEx) {
        if (expectedEx == null) {
            ValueAssertions.assertValueEquals(base.plus(temporalAmount), expectedYearMonth);
        } else {
            try {
                YearMonth result = base.plus(temporalAmount);
                Assertions.fail();
            } catch (Exception ex) {
                Assertions.assertTrue(expectedEx.isInstance(ex));
            }
        }
    }

    //-----------------------------------------------------------------------
    // minusYears()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_minusYears_long() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.minusYears(1), YearMonth.of(2007, 6));
    }

    @org.junit.jupiter.api.Test
    public void test_minusYears_long_noChange_equal() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.minusYears(0), test);
    }

    @org.junit.jupiter.api.Test
    public void test_minusYears_long_negative() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.minusYears(-1), YearMonth.of(2009, 6));
    }

    @org.junit.jupiter.api.Test
    public void test_minusYears_long_big() {
        YearMonth test = YearMonth.of(40, 6);
        ValueAssertions.assertValueEquals(test.minusYears(20L + Year.MAX_VALUE), YearMonth.of((int) (40L - 20L - Year.MAX_VALUE), 6));
    }

    @org.junit.jupiter.api.Test
    public void test_minusYears_long_invalidTooLarge() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MAX_VALUE, 6);
            test.minusYears(-1);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_minusYears_long_invalidTooLargeMaxSubtractMax() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MIN_VALUE, 12);
            test.minusYears(Long.MAX_VALUE);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_minusYears_long_invalidTooLargeMaxSubtractMin() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MIN_VALUE, 12);
            test.minusYears(Long.MIN_VALUE);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_minusYears_long_invalidTooSmall() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MIN_VALUE, 6);
            test.minusYears(1);
        });
    }

    //-----------------------------------------------------------------------
    // minusMonths()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_minusMonths_long() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.minusMonths(1), YearMonth.of(2008, 5));
    }

    @org.junit.jupiter.api.Test
    public void test_minusMonths_long_noChange_equal() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.minusMonths(0), test);
    }

    @org.junit.jupiter.api.Test
    public void test_minusMonths_long_overYears() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.minusMonths(6), YearMonth.of(2007, 12));
    }

    @org.junit.jupiter.api.Test
    public void test_minusMonths_long_negative() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.minusMonths(-1), YearMonth.of(2008, 7));
    }

    @org.junit.jupiter.api.Test
    public void test_minusMonths_long_negativeOverYear() {
        YearMonth test = YearMonth.of(2008, 6);
        ValueAssertions.assertValueEquals(test.minusMonths(-7), YearMonth.of(2009, 1));
    }

    @org.junit.jupiter.api.Test
    public void test_minusMonths_long_big() {
        YearMonth test = YearMonth.of(40, 6);
        long months = 20L + Integer.MAX_VALUE;
        ValueAssertions.assertValueEquals(test.minusMonths(months), YearMonth.of((int) (40L - months / 12), 6 - (int) (months % 12)));
    }

    @org.junit.jupiter.api.Test
    public void test_minusMonths_long_invalidTooLarge() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MAX_VALUE, 12);
            test.minusMonths(-1);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_minusMonths_long_invalidTooLargeMaxSubtractMax() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MAX_VALUE, 12);
            test.minusMonths(Long.MAX_VALUE);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_minusMonths_long_invalidTooLargeMaxSubtractMin() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MAX_VALUE, 12);
            test.minusMonths(Long.MIN_VALUE);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_minusMonths_long_invalidTooSmall() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth test = YearMonth.of(Year.MIN_VALUE, 1);
            test.minusMonths(1);
        });
    }

    //-----------------------------------------------------------------------
    // minus(long, TemporalUnit)
    //-----------------------------------------------------------------------
    
    Object[][] data_minus_long_TemporalUnit() {
        return new Object[][] {
            {YearMonth.of(1, 10), 1, ChronoUnit.YEARS, YearMonth.of(0, 10), null},
            {YearMonth.of(1, 10), 12, ChronoUnit.YEARS, YearMonth.of(-11, 10), null},
            {YearMonth.of(1, 10), 0, ChronoUnit.YEARS, YearMonth.of(1, 10), null},
            {YearMonth.of(999999999, 12), 0, ChronoUnit.YEARS, YearMonth.of(999999999, 12), null},
            {YearMonth.of(-999999999, 1), 0, ChronoUnit.YEARS, YearMonth.of(-999999999, 1), null},
            {YearMonth.of(0, 1), 999999999, ChronoUnit.YEARS, YearMonth.of(-999999999, 1), null},
            {YearMonth.of(0, 12), -999999999, ChronoUnit.YEARS, YearMonth.of(999999999, 12), null},

            {YearMonth.of(1, 10), 1, ChronoUnit.MONTHS, YearMonth.of(1, 9), null},
            {YearMonth.of(1, 10), 12, ChronoUnit.MONTHS, YearMonth.of(0, 10), null},
            {YearMonth.of(1, 10), 0, ChronoUnit.MONTHS, YearMonth.of(1, 10), null},
            {YearMonth.of(999999999, 12), 0, ChronoUnit.MONTHS, YearMonth.of(999999999, 12), null},
            {YearMonth.of(-999999999, 1), 0, ChronoUnit.MONTHS, YearMonth.of(-999999999, 1), null},
            {YearMonth.of(-999999999, 2), 1, ChronoUnit.MONTHS, YearMonth.of(-999999999, 1), null},
            {YearMonth.of(999999999, 11), -1, ChronoUnit.MONTHS, YearMonth.of(999999999, 12), null},

            {YearMonth.of(1, 10), 1, ChronoUnit.ERAS, YearMonth.of(0, 10), null},
            {YearMonth.of(5, 10), 1, ChronoUnit.CENTURIES, YearMonth.of(-95, 10), null},
            {YearMonth.of(5, 10), 1, ChronoUnit.DECADES, YearMonth.of(-5, 10), null},

            {YearMonth.of(999999999, 12), -1, ChronoUnit.MONTHS, null, DateTimeException.class},
            {YearMonth.of(-999999999, 1), 1, ChronoUnit.MONTHS, null, DateTimeException.class},

            {YearMonth.of(1, 1), 0, ChronoUnit.DAYS, null, DateTimeException.class},
            {YearMonth.of(1, 1), 0, ChronoUnit.WEEKS, null, DateTimeException.class},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_minus_long_TemporalUnit")
    public void test_minus_long_TemporalUnit(YearMonth base, long amount, TemporalUnit unit, YearMonth expectedYearMonth, Class<?> expectedEx) {
        if (expectedEx == null) {
            ValueAssertions.assertValueEquals(base.minus(amount, unit), expectedYearMonth);
        } else {
            try {
                YearMonth result = base.minus(amount, unit);
                Assertions.fail();
            } catch (Exception ex) {
                Assertions.assertTrue(expectedEx.isInstance(ex));
            }
        }
    }

    //-----------------------------------------------------------------------
    // minus(TemporalAmount)
    //-----------------------------------------------------------------------
    
    Object[][] data_minus_TemporalAmount() {
        return new Object[][] {
            {YearMonth.of(1, 1), Period.ofYears(1), YearMonth.of(0, 1), null},
            {YearMonth.of(1, 1), Period.ofYears(-12), YearMonth.of(13, 1), null},
            {YearMonth.of(1, 1), Period.ofYears(0), YearMonth.of(1, 1), null},
            {YearMonth.of(999999999, 12), Period.ofYears(0), YearMonth.of(999999999, 12), null},
            {YearMonth.of(-999999999, 1), Period.ofYears(0), YearMonth.of(-999999999, 1), null},
            {YearMonth.of(0, 1), Period.ofYears(999999999), YearMonth.of(-999999999, 1), null},
            {YearMonth.of(0, 12), Period.ofYears(-999999999), YearMonth.of(999999999, 12), null},

            {YearMonth.of(1, 1), Period.ofMonths(1), YearMonth.of(0, 12), null},
            {YearMonth.of(1, 1), Period.ofMonths(-12), YearMonth.of(2, 1), null},
            {YearMonth.of(1, 1), Period.ofMonths(121), YearMonth.of(-10, 12), null},
            {YearMonth.of(1, 1), Period.ofMonths(0), YearMonth.of(1, 1), null},
            {YearMonth.of(999999999, 12), Period.ofMonths(0), YearMonth.of(999999999, 12), null},
            {YearMonth.of(-999999999, 1), Period.ofMonths(0), YearMonth.of(-999999999, 1), null},
            {YearMonth.of(-999999999, 2), Period.ofMonths(1), YearMonth.of(-999999999, 1), null},
            {YearMonth.of(999999999, 11), Period.ofMonths(-1), YearMonth.of(999999999, 12), null},

            {YearMonth.of(1, 1), Period.ofYears(1).withMonths(2), YearMonth.of(-1, 11), null},
            {YearMonth.of(1, 1), Period.ofYears(-12).withMonths(-1), YearMonth.of(13, 2), null},

            {YearMonth.of(1, 1), Period.ofMonths(2).withYears(1), YearMonth.of(-1, 11), null},
            {YearMonth.of(1, 1), Period.ofMonths(-1).withYears(-12), YearMonth.of(13, 2), null},

            {YearMonth.of(1, 1), Period.ofDays(365), null, DateTimeException.class},
            {YearMonth.of(1, 1), Duration.ofDays(365), null, DateTimeException.class},
            {YearMonth.of(1, 1), Duration.ofHours(365*24), null, DateTimeException.class},
            {YearMonth.of(1, 1), Duration.ofMinutes(365*24*60), null, DateTimeException.class},
            {YearMonth.of(1, 1), Duration.ofSeconds(365*24*3600), null, DateTimeException.class},
            {YearMonth.of(1, 1), Duration.ofNanos(365*24*3600*1000000000), null, DateTimeException.class},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_minus_TemporalAmount")
    public void test_minus_TemporalAmount(YearMonth base, TemporalAmount temporalAmount, YearMonth expectedYearMonth, Class<?> expectedEx) {
        if (expectedEx == null) {
            ValueAssertions.assertValueEquals(base.minus(temporalAmount), expectedYearMonth);
        } else {
            try {
                YearMonth result = base.minus(temporalAmount);
                Assertions.fail();
            } catch (Exception ex) {
                Assertions.assertTrue(expectedEx.isInstance(ex));
            }
        }
    }

    //-----------------------------------------------------------------------
    // adjustInto()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_adjustDate() {
        YearMonth test = YearMonth.of(2008, 6);
        LocalDate date = LocalDate.of(2007, 1, 1);
        ValueAssertions.assertValueEquals(test.adjustInto(date), LocalDate.of(2008, 6, 1));
    }

    @org.junit.jupiter.api.Test
    public void test_adjustDate_preserveDoM() {
        YearMonth test = YearMonth.of(2011, 3);
        LocalDate date = LocalDate.of(2008, 2, 29);
        ValueAssertions.assertValueEquals(test.adjustInto(date), LocalDate.of(2011, 3, 29));
    }

    @org.junit.jupiter.api.Test
    public void test_adjustDate_resolve() {
        YearMonth test = YearMonth.of(2007, 2);
        LocalDate date = LocalDate.of(2008, 3, 31);
        ValueAssertions.assertValueEquals(test.adjustInto(date), LocalDate.of(2007, 2, 28));
    }

    @org.junit.jupiter.api.Test
    public void test_adjustDate_equal() {
        YearMonth test = YearMonth.of(2008, 6);
        LocalDate date = LocalDate.of(2008, 6, 30);
        ValueAssertions.assertValueEquals(test.adjustInto(date), date);
    }

    @org.junit.jupiter.api.Test
    public void test_adjustDate_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TEST_2008_06.adjustInto((LocalDate) null);
        });
    }

    //-----------------------------------------------------------------------
    // isLeapYear()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_isLeapYear() {
        ValueAssertions.assertValueEquals(YearMonth.of(2007, 6).isLeapYear(), false);
        ValueAssertions.assertValueEquals(YearMonth.of(2008, 6).isLeapYear(), true);
    }

    //-----------------------------------------------------------------------
    // lengthOfMonth()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_lengthOfMonth_june() {
        YearMonth test = YearMonth.of(2007, 6);
        ValueAssertions.assertValueEquals(test.lengthOfMonth(), 30);
    }

    @org.junit.jupiter.api.Test
    public void test_lengthOfMonth_febNonLeap() {
        YearMonth test = YearMonth.of(2007, 2);
        ValueAssertions.assertValueEquals(test.lengthOfMonth(), 28);
    }

    @org.junit.jupiter.api.Test
    public void test_lengthOfMonth_febLeap() {
        YearMonth test = YearMonth.of(2008, 2);
        ValueAssertions.assertValueEquals(test.lengthOfMonth(), 29);
    }

    //-----------------------------------------------------------------------
    // lengthOfYear()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_lengthOfYear() {
        ValueAssertions.assertValueEquals(YearMonth.of(2007, 6).lengthOfYear(), 365);
        ValueAssertions.assertValueEquals(YearMonth.of(2008, 6).lengthOfYear(), 366);
    }

    //-----------------------------------------------------------------------
    // isValidDay(int)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_isValidDay_int_june() {
        YearMonth test = YearMonth.of(2007, 6);
        ValueAssertions.assertValueEquals(test.isValidDay(1), true);
        ValueAssertions.assertValueEquals(test.isValidDay(30), true);

        ValueAssertions.assertValueEquals(test.isValidDay(-1), false);
        ValueAssertions.assertValueEquals(test.isValidDay(0), false);
        ValueAssertions.assertValueEquals(test.isValidDay(31), false);
        ValueAssertions.assertValueEquals(test.isValidDay(32), false);
    }

    @org.junit.jupiter.api.Test
    public void test_isValidDay_int_febNonLeap() {
        YearMonth test = YearMonth.of(2007, 2);
        ValueAssertions.assertValueEquals(test.isValidDay(1), true);
        ValueAssertions.assertValueEquals(test.isValidDay(28), true);

        ValueAssertions.assertValueEquals(test.isValidDay(-1), false);
        ValueAssertions.assertValueEquals(test.isValidDay(0), false);
        ValueAssertions.assertValueEquals(test.isValidDay(29), false);
        ValueAssertions.assertValueEquals(test.isValidDay(32), false);
    }

    @org.junit.jupiter.api.Test
    public void test_isValidDay_int_febLeap() {
        YearMonth test = YearMonth.of(2008, 2);
        ValueAssertions.assertValueEquals(test.isValidDay(1), true);
        ValueAssertions.assertValueEquals(test.isValidDay(29), true);

        ValueAssertions.assertValueEquals(test.isValidDay(-1), false);
        ValueAssertions.assertValueEquals(test.isValidDay(0), false);
        ValueAssertions.assertValueEquals(test.isValidDay(30), false);
        ValueAssertions.assertValueEquals(test.isValidDay(32), false);
    }

    //-----------------------------------------------------------------------
    // until(Temporal, TemporalUnit)
    //-----------------------------------------------------------------------
    
    Object[][] data_periodUntilUnit() {
        return new Object[][] {
                {ym(2000, 1), ym(-1, 12), MONTHS, -2000 * 12 - 1},
                {ym(2000, 1), ym(0, 1), MONTHS, -2000 * 12},
                {ym(2000, 1), ym(0, 12), MONTHS, -1999 * 12 - 1},
                {ym(2000, 1), ym(1, 1), MONTHS, -1999 * 12},
                {ym(2000, 1), ym(1999, 12), MONTHS, -1},
                {ym(2000, 1), ym(2000, 1), MONTHS, 0},
                {ym(2000, 1), ym(2000, 2), MONTHS, 1},
                {ym(2000, 1), ym(2000, 3), MONTHS, 2},
                {ym(2000, 1), ym(2000, 12), MONTHS, 11},
                {ym(2000, 1), ym(2001, 1), MONTHS, 12},
                {ym(2000, 1), ym(2246, 5), MONTHS, 246 * 12 + 4},

                {ym(2000, 1), ym(-1, 12), YEARS, -2000},
                {ym(2000, 1), ym(0, 1), YEARS, -2000},
                {ym(2000, 1), ym(0, 12), YEARS, -1999},
                {ym(2000, 1), ym(1, 1), YEARS, -1999},
                {ym(2000, 1), ym(1998, 12), YEARS, -1},
                {ym(2000, 1), ym(1999, 1), YEARS, -1},
                {ym(2000, 1), ym(1999, 2), YEARS, 0},
                {ym(2000, 1), ym(1999, 12), YEARS, 0},
                {ym(2000, 1), ym(2000, 1), YEARS, 0},
                {ym(2000, 1), ym(2000, 2), YEARS, 0},
                {ym(2000, 1), ym(2000, 12), YEARS, 0},
                {ym(2000, 1), ym(2001, 1), YEARS, 1},
                {ym(2000, 1), ym(2246, 5), YEARS, 246},

                {ym(2000, 5), ym(-1, 5), DECADES, -200},
                {ym(2000, 5), ym(0, 4), DECADES, -200},
                {ym(2000, 5), ym(0, 5), DECADES, -200},
                {ym(2000, 5), ym(0, 6), DECADES, -199},
                {ym(2000, 5), ym(1, 5), DECADES, -199},
                {ym(2000, 5), ym(1990, 4), DECADES, -1},
                {ym(2000, 5), ym(1990, 5), DECADES, -1},
                {ym(2000, 5), ym(1990, 6), DECADES, 0},
                {ym(2000, 5), ym(2000, 4), DECADES, 0},
                {ym(2000, 5), ym(2000, 5), DECADES, 0},
                {ym(2000, 5), ym(2000, 6), DECADES, 0},
                {ym(2000, 5), ym(2010, 4), DECADES, 0},
                {ym(2000, 5), ym(2010, 5), DECADES, 1},
                {ym(2000, 5), ym(2010, 6), DECADES, 1},

                {ym(2000, 5), ym(-1, 5), CENTURIES, -20},
                {ym(2000, 5), ym(0, 4), CENTURIES, -20},
                {ym(2000, 5), ym(0, 5), CENTURIES, -20},
                {ym(2000, 5), ym(0, 6), CENTURIES, -19},
                {ym(2000, 5), ym(1, 5), CENTURIES, -19},
                {ym(2000, 5), ym(1900, 4), CENTURIES, -1},
                {ym(2000, 5), ym(1900, 5), CENTURIES, -1},
                {ym(2000, 5), ym(1900, 6), CENTURIES, 0},
                {ym(2000, 5), ym(2000, 4), CENTURIES, 0},
                {ym(2000, 5), ym(2000, 5), CENTURIES, 0},
                {ym(2000, 5), ym(2000, 6), CENTURIES, 0},
                {ym(2000, 5), ym(2100, 4), CENTURIES, 0},
                {ym(2000, 5), ym(2100, 5), CENTURIES, 1},
                {ym(2000, 5), ym(2100, 6), CENTURIES, 1},

                {ym(2000, 5), ym(-1, 5), MILLENNIA, -2},
                {ym(2000, 5), ym(0, 4), MILLENNIA, -2},
                {ym(2000, 5), ym(0, 5), MILLENNIA, -2},
                {ym(2000, 5), ym(0, 6), MILLENNIA, -1},
                {ym(2000, 5), ym(1, 5), MILLENNIA, -1},
                {ym(2000, 5), ym(1000, 4), MILLENNIA, -1},
                {ym(2000, 5), ym(1000, 5), MILLENNIA, -1},
                {ym(2000, 5), ym(1000, 6), MILLENNIA, 0},
                {ym(2000, 5), ym(2000, 4), MILLENNIA, 0},
                {ym(2000, 5), ym(2000, 5), MILLENNIA, 0},
                {ym(2000, 5), ym(2000, 6), MILLENNIA, 0},
                {ym(2000, 5), ym(3000, 4), MILLENNIA, 0},
                {ym(2000, 5), ym(3000, 5), MILLENNIA, 1},
                {ym(2000, 5), ym(3000, 5), MILLENNIA, 1},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_periodUntilUnit")
    public void test_until_TemporalUnit(YearMonth ym1, YearMonth ym2, TemporalUnit unit, long expected) {
        long amount = ym1.until(ym2, unit);
        ValueAssertions.assertValueEquals(amount, expected);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_periodUntilUnit")
    public void test_until_TemporalUnit_negated(YearMonth ym1, YearMonth ym2, TemporalUnit unit, long expected) {
        long amount = ym2.until(ym1, unit);
        ValueAssertions.assertValueEquals(amount, -expected);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_periodUntilUnit")
    public void test_until_TemporalUnit_between(YearMonth ym1, YearMonth ym2, TemporalUnit unit, long expected) {
        long amount = unit.between(ym1, ym2);
        ValueAssertions.assertValueEquals(amount, expected);
    }

    @org.junit.jupiter.api.Test
    public void test_until_convertedType() {
        YearMonth start = YearMonth.of(2010, 6);
        LocalDate end = start.plusMonths(2).atDay(12);
        ValueAssertions.assertValueEquals(start.until(end, MONTHS), 2);
    }

    @org.junit.jupiter.api.Test
    public void test_until_invalidType() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            YearMonth start = YearMonth.of(2010, 6);
            start.until(LocalTime.of(11, 30), MONTHS);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_until_TemporalUnit_unsupportedUnit() {
        Assertions.assertThrows(UnsupportedTemporalTypeException.class, () -> {
            TEST_2008_06.until(TEST_2008_06, HOURS);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_until_TemporalUnit_nullEnd() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TEST_2008_06.until(null, DAYS);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_until_TemporalUnit_nullUnit() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TEST_2008_06.until(TEST_2008_06, null);
        });
    }

    //-----------------------------------------------------------------------
    // format(DateTimeFormatter)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_format_formatter() {
        DateTimeFormatter f = DateTimeFormatter.ofPattern("y M");
        String t = YearMonth.of(2010, 12).format(f);
        ValueAssertions.assertValueEquals(t, "2010 12");
    }

    @org.junit.jupiter.api.Test
    public void test_format_formatter_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            YearMonth.of(2010, 12).format(null);
        });
    }

    //-----------------------------------------------------------------------
    // atDay(int)
    //-----------------------------------------------------------------------
    
    Object[][] data_atDay() {
        return new Object[][] {
                {YearMonth.of(2008, 6), 8, LocalDate.of(2008, 6, 8)},

                {YearMonth.of(2008, 1), 31, LocalDate.of(2008, 1, 31)},
                {YearMonth.of(2008, 2), 29, LocalDate.of(2008, 2, 29)},
                {YearMonth.of(2008, 3), 31, LocalDate.of(2008, 3, 31)},
                {YearMonth.of(2008, 4), 30, LocalDate.of(2008, 4, 30)},

                {YearMonth.of(2009, 1), 32, null},
                {YearMonth.of(2009, 1), 0, null},
                {YearMonth.of(2009, 2), 29, null},
                {YearMonth.of(2009, 2), 30, null},
                {YearMonth.of(2009, 2), 31, null},
                {YearMonth.of(2009, 4), 31, null},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_atDay")
    public void test_atDay(YearMonth test, int day, LocalDate expected) {
        if (expected != null) {
            ValueAssertions.assertValueEquals(test.atDay(day), expected);
        } else {
            try {
                test.atDay(day);
                Assertions.fail();
            } catch (DateTimeException ex) {
                // expected
            }
        }
    }

    //-----------------------------------------------------------------------
    // atEndOfMonth()
    //-----------------------------------------------------------------------
    
    Object[][] data_atEndOfMonth() {
        return new Object[][] {
                {YearMonth.of(2008, 1), LocalDate.of(2008, 1, 31)},
                {YearMonth.of(2008, 2), LocalDate.of(2008, 2, 29)},
                {YearMonth.of(2008, 3), LocalDate.of(2008, 3, 31)},
                {YearMonth.of(2008, 4), LocalDate.of(2008, 4, 30)},
                {YearMonth.of(2008, 5), LocalDate.of(2008, 5, 31)},
                {YearMonth.of(2008, 6), LocalDate.of(2008, 6, 30)},
                {YearMonth.of(2008, 12), LocalDate.of(2008, 12, 31)},

                {YearMonth.of(2009, 1), LocalDate.of(2009, 1, 31)},
                {YearMonth.of(2009, 2), LocalDate.of(2009, 2, 28)},
                {YearMonth.of(2009, 3), LocalDate.of(2009, 3, 31)},
                {YearMonth.of(2009, 4), LocalDate.of(2009, 4, 30)},
                {YearMonth.of(2009, 5), LocalDate.of(2009, 5, 31)},
                {YearMonth.of(2009, 6), LocalDate.of(2009, 6, 30)},
                {YearMonth.of(2009, 12), LocalDate.of(2009, 12, 31)},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_atEndOfMonth")
    public void test_atEndOfMonth(YearMonth test, LocalDate expected) {
        ValueAssertions.assertValueEquals(test.atEndOfMonth(), expected);
    }

    //-----------------------------------------------------------------------
    // compareTo()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_comparisons() {
        doTest_comparisons_YearMonth(
            YearMonth.of(-1, 1),
            YearMonth.of(0, 1),
            YearMonth.of(0, 12),
            YearMonth.of(1, 1),
            YearMonth.of(1, 2),
            YearMonth.of(1, 12),
            YearMonth.of(2008, 1),
            YearMonth.of(2008, 6),
            YearMonth.of(2008, 12)
        );
    }

    void doTest_comparisons_YearMonth(YearMonth... localDates) {
        for (int i = 0; i < localDates.length; i++) {
            YearMonth a = localDates[i];
            for (int j = 0; j < localDates.length; j++) {
                YearMonth b = localDates[j];
                if (i < j) {
                    Assertions.assertTrue(a.compareTo(b) < 0, a + " <=> " + b);
                    ValueAssertions.assertValueEquals(a.isBefore(b), true, a + " <=> " + b);
                    ValueAssertions.assertValueEquals(a.isAfter(b), false, a + " <=> " + b);
                    ValueAssertions.assertValueEquals(a.equals(b), false, a + " <=> " + b);
                } else if (i > j) {
                    Assertions.assertTrue(a.compareTo(b) > 0, a + " <=> " + b);
                    ValueAssertions.assertValueEquals(a.isBefore(b), false, a + " <=> " + b);
                    ValueAssertions.assertValueEquals(a.isAfter(b), true, a + " <=> " + b);
                    ValueAssertions.assertValueEquals(a.equals(b), false, a + " <=> " + b);
                } else {
                    ValueAssertions.assertValueEquals(a.compareTo(b), 0, a + " <=> " + b);
                    ValueAssertions.assertValueEquals(a.isBefore(b), false, a + " <=> " + b);
                    ValueAssertions.assertValueEquals(a.isAfter(b), false, a + " <=> " + b);
                    ValueAssertions.assertValueEquals(a.equals(b), true, a + " <=> " + b);
                }
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void test_compareTo_ObjectNull() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TEST_2008_06.compareTo(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_isBefore_ObjectNull() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TEST_2008_06.isBefore(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_isAfter_ObjectNull() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TEST_2008_06.isAfter(null);
        });
    }

    //-----------------------------------------------------------------------
    // equals()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_equals() {
        YearMonth a = YearMonth.of(2008, 6);
        YearMonth b = YearMonth.of(2008, 6);
        YearMonth c = YearMonth.of(2007, 6);
        YearMonth d = YearMonth.of(2008, 5);

        ValueAssertions.assertValueEquals(a.equals(a), true);
        ValueAssertions.assertValueEquals(a.equals(b), true);
        ValueAssertions.assertValueEquals(a.equals(c), false);
        ValueAssertions.assertValueEquals(a.equals(d), false);

        ValueAssertions.assertValueEquals(b.equals(a), true);
        ValueAssertions.assertValueEquals(b.equals(b), true);
        ValueAssertions.assertValueEquals(b.equals(c), false);
        ValueAssertions.assertValueEquals(b.equals(d), false);

        ValueAssertions.assertValueEquals(c.equals(a), false);
        ValueAssertions.assertValueEquals(c.equals(b), false);
        ValueAssertions.assertValueEquals(c.equals(c), true);
        ValueAssertions.assertValueEquals(c.equals(d), false);

        ValueAssertions.assertValueEquals(d.equals(a), false);
        ValueAssertions.assertValueEquals(d.equals(b), false);
        ValueAssertions.assertValueEquals(d.equals(c), false);
        ValueAssertions.assertValueEquals(d.equals(d), true);
    }

    @org.junit.jupiter.api.Test
    public void test_equals_itself_true() {
        ValueAssertions.assertValueEquals(TEST_2008_06.equals(TEST_2008_06), true);
    }

    @org.junit.jupiter.api.Test
    public void test_equals_string_false() {
        ValueAssertions.assertValueEquals(TEST_2008_06.equals("2007-07-15"), false);
    }

    @org.junit.jupiter.api.Test
    public void test_equals_null_false() {
        ValueAssertions.assertValueEquals(TEST_2008_06.equals(null), false);
    }

    //-----------------------------------------------------------------------
    // hashCode()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleDates")
    public void test_hashCode(int y, int m) {
        YearMonth a = YearMonth.of(y, m);
        ValueAssertions.assertValueEquals(a.hashCode(), a.hashCode());
        YearMonth b = YearMonth.of(y, m);
        ValueAssertions.assertValueEquals(a.hashCode(), b.hashCode());
    }

    @org.junit.jupiter.api.Test
    public void test_hashCode_unique() {
        Set<Integer> uniques = new HashSet<Integer>(201 * 12);
        for (int i = 1900; i <= 2100; i++) {
            for (int j = 1; j <= 12; j++) {
                Assertions.assertTrue(uniques.add(YearMonth.of(i, j).hashCode()));
            }
        }
    }

    //-----------------------------------------------------------------------
    // toString()
    //-----------------------------------------------------------------------
    
    Object[][] provider_sampleToString() {
        return new Object[][] {
            {2008, 1, "2008-01"},
            {2008, 12, "2008-12"},
            {7, 5, "0007-05"},
            {0, 5, "0000-05"},
            {-1, 1, "-0001-01"},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleToString")
    public void test_toString(int y, int m, String expected) {
        YearMonth test = YearMonth.of(y, m);
        String str = test.toString();
        ValueAssertions.assertValueEquals(str, expected);
    }

    private YearMonth ym(int year, int month) {
        return YearMonth.of(year, month);
    }

}
