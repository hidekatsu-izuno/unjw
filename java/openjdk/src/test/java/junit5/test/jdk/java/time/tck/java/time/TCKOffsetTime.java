/*
 * Copyright (c) 2012, 2017, Oracle and/or its affiliates. All rights reserved.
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
import static java.time.temporal.ChronoField.AMPM_OF_DAY;
import static java.time.temporal.ChronoField.CLOCK_HOUR_OF_AMPM;
import static java.time.temporal.ChronoField.CLOCK_HOUR_OF_DAY;
import static java.time.temporal.ChronoField.HOUR_OF_AMPM;
import static java.time.temporal.ChronoField.HOUR_OF_DAY;
import static java.time.temporal.ChronoField.MICRO_OF_DAY;
import static java.time.temporal.ChronoField.MICRO_OF_SECOND;
import static java.time.temporal.ChronoField.MILLI_OF_DAY;
import static java.time.temporal.ChronoField.MILLI_OF_SECOND;
import static java.time.temporal.ChronoField.MINUTE_OF_DAY;
import static java.time.temporal.ChronoField.MINUTE_OF_HOUR;
import static java.time.temporal.ChronoField.NANO_OF_DAY;
import static java.time.temporal.ChronoField.NANO_OF_SECOND;
import static java.time.temporal.ChronoField.OFFSET_SECONDS;
import static java.time.temporal.ChronoField.SECOND_OF_DAY;
import static java.time.temporal.ChronoField.SECOND_OF_MINUTE;
import static java.time.temporal.ChronoUnit.MONTHS;
import static java.time.temporal.ChronoUnit.DAYS;
import static java.time.temporal.ChronoUnit.HOURS;
import static java.time.temporal.ChronoUnit.MINUTES;
import static java.time.temporal.ChronoUnit.MICROS;
import static java.time.temporal.ChronoUnit.MILLIS;
import static java.time.temporal.ChronoUnit.HALF_DAYS;
import static java.time.temporal.ChronoUnit.NANOS;
import static java.time.temporal.ChronoUnit.SECONDS;

import java.time.Clock;
import java.time.DateTimeException;
import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.OffsetDateTime;
import java.time.OffsetTime;
import java.time.Period;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.time.ZonedDateTime;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeParseException;
import java.time.temporal.ChronoField;
import java.time.temporal.ChronoUnit;
import java.time.temporal.JulianFields;
import java.time.temporal.Temporal;
import java.time.temporal.TemporalAccessor;
import java.time.temporal.TemporalAdjuster;
import java.time.temporal.TemporalAmount;
import java.time.temporal.TemporalField;
import java.time.temporal.TemporalQueries;
import java.time.temporal.TemporalQuery;
import java.time.temporal.TemporalUnit;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;




import test.java.time.MockSimplePeriod;

/**
 * Test OffsetTime.
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)

public class TCKOffsetTime extends AbstractDateTimeTest {

    private static final ZoneId ZONE_GAZA = ZoneId.of("Asia/Gaza");
    private static final ZoneOffset OFFSET_PONE = ZoneOffset.ofHours(1);
    private static final ZoneOffset OFFSET_PTWO = ZoneOffset.ofHours(2);
    private static final ZoneOffset OFFSET_MTWO = ZoneOffset.ofHours(-2);
    private static final LocalDate DATE = LocalDate.of(2008, 12, 3);
    private OffsetTime TEST_11_30_59_500_PONE;

    @org.junit.jupiter.api.BeforeEach
    public void setUp() {
        TEST_11_30_59_500_PONE = OffsetTime.of(11, 30, 59, 500, OFFSET_PONE);
    }

    //-----------------------------------------------------------------------
    @Override
    protected List<TemporalAccessor> samples() {
        TemporalAccessor[] array = {TEST_11_30_59_500_PONE, OffsetTime.MIN, OffsetTime.MAX};
        return Arrays.asList(array);
    }

    @Override
    protected List<TemporalField> validFields() {
        TemporalField[] array = {
            NANO_OF_SECOND,
            NANO_OF_DAY,
            MICRO_OF_SECOND,
            MICRO_OF_DAY,
            MILLI_OF_SECOND,
            MILLI_OF_DAY,
            SECOND_OF_MINUTE,
            SECOND_OF_DAY,
            MINUTE_OF_HOUR,
            MINUTE_OF_DAY,
            CLOCK_HOUR_OF_AMPM,
            HOUR_OF_AMPM,
            CLOCK_HOUR_OF_DAY,
            HOUR_OF_DAY,
            AMPM_OF_DAY,
            OFFSET_SECONDS,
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
    // constants
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void constant_MIN() {
        check(OffsetTime.MIN, 0, 0, 0, 0, ZoneOffset.MAX);
    }

    @org.junit.jupiter.api.Test
    public void constant_MAX() {
        check(OffsetTime.MAX, 23, 59, 59, 999999999, ZoneOffset.MIN);
    }

    //-----------------------------------------------------------------------
    // now()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void now() {
        final long DELTA = 20_000_000_000L;    // 20 seconds of nanos leeway
        ZonedDateTime nowDT = ZonedDateTime.now();

        OffsetTime expected = OffsetTime.now(Clock.systemDefaultZone());
        OffsetTime test = OffsetTime.now();
        long diff = Math.abs(test.toLocalTime().toNanoOfDay() - expected.toLocalTime().toNanoOfDay());
        if (diff >= DELTA) {
            // may be date change
            expected = OffsetTime.now(Clock.systemDefaultZone());
            test = OffsetTime.now();
            diff = Math.abs(test.toLocalTime().toNanoOfDay() - expected.toLocalTime().toNanoOfDay());
        }
        Assertions.assertTrue(diff < DELTA);
        ValueAssertions.assertValueEquals(test.getOffset(), nowDT.getOffset());
    }

    //-----------------------------------------------------------------------
    // now(Clock)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void now_Clock_allSecsInDay() {
        for (int i = 0; i < (2 * 24 * 60 * 60); i++) {
            Instant instant = Instant.ofEpochSecond(i, 8);
            Clock clock = Clock.fixed(instant, ZoneOffset.UTC);
            OffsetTime test = OffsetTime.now(clock);
            ValueAssertions.assertValueEquals(test.getHour(), (i / (60 * 60)) % 24);
            ValueAssertions.assertValueEquals(test.getMinute(), (i / 60) % 60);
            ValueAssertions.assertValueEquals(test.getSecond(), i % 60);
            ValueAssertions.assertValueEquals(test.getNano(), 8);
            ValueAssertions.assertValueEquals(test.getOffset(), ZoneOffset.UTC);
        }
    }

    @org.junit.jupiter.api.Test
    public void now_Clock_beforeEpoch() {
        for (int i =-1; i >= -(24 * 60 * 60); i--) {
            Instant instant = Instant.ofEpochSecond(i, 8);
            Clock clock = Clock.fixed(instant, ZoneOffset.UTC);
            OffsetTime test = OffsetTime.now(clock);
            ValueAssertions.assertValueEquals(test.getHour(), ((i + 24 * 60 * 60) / (60 * 60)) % 24);
            ValueAssertions.assertValueEquals(test.getMinute(), ((i + 24 * 60 * 60) / 60) % 60);
            ValueAssertions.assertValueEquals(test.getSecond(), (i + 24 * 60 * 60) % 60);
            ValueAssertions.assertValueEquals(test.getNano(), 8);
            ValueAssertions.assertValueEquals(test.getOffset(), ZoneOffset.UTC);
        }
    }

    @org.junit.jupiter.api.Test
    public void now_Clock_offsets() {
        Instant base = LocalDateTime.of(1970, 1, 1, 12, 0).toInstant(ZoneOffset.UTC);
        for (int i = -9; i < 15; i++) {
            ZoneOffset offset = ZoneOffset.ofHours(i);
            Clock clock = Clock.fixed(base, offset);
            OffsetTime test = OffsetTime.now(clock);
            ValueAssertions.assertValueEquals(test.getHour(), (12 + i) % 24);
            ValueAssertions.assertValueEquals(test.getMinute(), 0);
            ValueAssertions.assertValueEquals(test.getSecond(), 0);
            ValueAssertions.assertValueEquals(test.getNano(), 0);
            ValueAssertions.assertValueEquals(test.getOffset(), offset);
        }
    }

    @org.junit.jupiter.api.Test
    public void now_Clock_nullZoneId() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime.now((ZoneId) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void now_Clock_nullClock() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime.now((Clock) null);
        });
    }

    //-----------------------------------------------------------------------
    // factories
    //-----------------------------------------------------------------------
    private void check(OffsetTime test, int h, int m, int s, int n, ZoneOffset offset) {
        ValueAssertions.assertValueEquals(test.toLocalTime(), LocalTime.of(h, m, s, n));
        ValueAssertions.assertValueEquals(test.getOffset(), offset);

        ValueAssertions.assertValueEquals(test.getHour(), h);
        ValueAssertions.assertValueEquals(test.getMinute(), m);
        ValueAssertions.assertValueEquals(test.getSecond(), s);
        ValueAssertions.assertValueEquals(test.getNano(), n);

        ValueAssertions.assertValueEquals(test, test);
        ValueAssertions.assertValueEquals(test.hashCode(), test.hashCode());
        ValueAssertions.assertValueEquals(OffsetTime.of(LocalTime.of(h, m, s, n), offset), test);
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_intsHMSN() {
        OffsetTime test = OffsetTime.of(11, 30, 10, 500, OFFSET_PONE);
        check(test, 11, 30, 10, 500, OFFSET_PONE);
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_LocalTimeZoneOffset() {
        LocalTime localTime = LocalTime.of(11, 30, 10, 500);
        OffsetTime test = OffsetTime.of(localTime, OFFSET_PONE);
        check(test, 11, 30, 10, 500, OFFSET_PONE);
    }

    @org.junit.jupiter.api.Test
    public void factory_LocalTimeZoneOffset_nullTime() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime.of((LocalTime) null, OFFSET_PONE);
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_LocalTimeZoneOffset_nullOffset() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            LocalTime localTime = LocalTime.of(11, 30, 10, 500);
            OffsetTime.of(localTime, (ZoneOffset) null);
        });
    }

    //-----------------------------------------------------------------------
    // ofInstant()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_ofInstant_nullInstant() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime.ofInstant((Instant) null, ZoneOffset.UTC);
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_ofInstant_nullOffset() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Instant instant = Instant.ofEpochSecond(0L);
            OffsetTime.ofInstant(instant, (ZoneOffset) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_ofInstant_allSecsInDay() {
        for (int i = 0; i < (2 * 24 * 60 * 60); i++) {
            Instant instant = Instant.ofEpochSecond(i, 8);
            OffsetTime test = OffsetTime.ofInstant(instant, ZoneOffset.UTC);
            ValueAssertions.assertValueEquals(test.getHour(), (i / (60 * 60)) % 24);
            ValueAssertions.assertValueEquals(test.getMinute(), (i / 60) % 60);
            ValueAssertions.assertValueEquals(test.getSecond(), i % 60);
            ValueAssertions.assertValueEquals(test.getNano(), 8);
        }
    }

    @org.junit.jupiter.api.Test
    public void factory_ofInstant_beforeEpoch() {
        for (int i =-1; i >= -(24 * 60 * 60); i--) {
            Instant instant = Instant.ofEpochSecond(i, 8);
            OffsetTime test = OffsetTime.ofInstant(instant, ZoneOffset.UTC);
            ValueAssertions.assertValueEquals(test.getHour(), ((i + 24 * 60 * 60) / (60 * 60)) % 24);
            ValueAssertions.assertValueEquals(test.getMinute(), ((i + 24 * 60 * 60) / 60) % 60);
            ValueAssertions.assertValueEquals(test.getSecond(), (i + 24 * 60 * 60) % 60);
            ValueAssertions.assertValueEquals(test.getNano(), 8);
        }
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_ofInstant_maxYear() {
        OffsetTime test = OffsetTime.ofInstant(Instant.MAX, ZoneOffset.UTC);
        ValueAssertions.assertValueEquals(test.getHour(), 23);
        ValueAssertions.assertValueEquals(test.getMinute(), 59);
        ValueAssertions.assertValueEquals(test.getSecond(), 59);
        ValueAssertions.assertValueEquals(test.getNano(), 999_999_999);
    }

    @org.junit.jupiter.api.Test
    public void factory_ofInstant_minYear() {
        OffsetTime test = OffsetTime.ofInstant(Instant.MIN, ZoneOffset.UTC);
        ValueAssertions.assertValueEquals(test.getHour(), 0);
        ValueAssertions.assertValueEquals(test.getMinute(), 0);
        ValueAssertions.assertValueEquals(test.getSecond(), 0);
        ValueAssertions.assertValueEquals(test.getNano(), 0);
    }

    //-----------------------------------------------------------------------
    // from(TemporalAccessor)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_from_TemporalAccessor_OT() {
        ValueAssertions.assertValueEquals(OffsetTime.from(OffsetTime.of(17, 30, 0, 0, OFFSET_PONE)), OffsetTime.of(17, 30, 0, 0, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_from_TemporalAccessor_ZDT() {
        ZonedDateTime base = LocalDateTime.of(2007, 7, 15, 11, 30, 59, 500).atZone(OFFSET_PONE);
        ValueAssertions.assertValueEquals(OffsetTime.from(base), TEST_11_30_59_500_PONE);
    }

    @org.junit.jupiter.api.Test
    public void factory_from_TemporalAccessor_invalid_noDerive() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            OffsetTime.from(LocalDate.of(2007, 7, 15));
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_from_TemporalAccessor_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime.from((TemporalAccessor) null);
        });
    }

    //-----------------------------------------------------------------------
    // parse()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleToString")
    public void factory_parse_validText(int h, int m, int s, int n, String offsetId, String parsable) {
        OffsetTime t = OffsetTime.parse(parsable);
        Assertions.assertNotNull(t, parsable);
        check(t, h, m, s, n, ZoneOffset.of(offsetId));
    }

    
    Object[][] provider_sampleBadParse() {
        return new Object[][]{
                {"00;00"},
                {"12-00"},
                {"-01:00"},
                {"00:00:00-09"},
                {"00:00:00,09"},
                {"00:00:abs"},
                {"11"},
                {"11:30"},
                {"11:30+01:00[Europe/Paris]"},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleBadParse")
    public void factory_parse_invalidText(String unparsable) {
        Assertions.assertThrows(DateTimeParseException.class, () -> {
            OffsetTime.parse(unparsable);
        });
    }

    //-----------------------------------------------------------------------s
    @org.junit.jupiter.api.Test
    public void factory_parse_illegalHour() {
        Assertions.assertThrows(DateTimeParseException.class, () -> {
            OffsetTime.parse("25:00+01:00");
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_parse_illegalMinute() {
        Assertions.assertThrows(DateTimeParseException.class, () -> {
            OffsetTime.parse("12:60+01:00");
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_parse_illegalSecond() {
        Assertions.assertThrows(DateTimeParseException.class, () -> {
            OffsetTime.parse("12:12:60+01:00");
        });
    }

    //-----------------------------------------------------------------------
    // parse(DateTimeFormatter)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_parse_formatter() {
        DateTimeFormatter f = DateTimeFormatter.ofPattern("H m s XXX");
        OffsetTime test = OffsetTime.parse("11 30 0 +01:00", f);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(11, 30, 0, 0, ZoneOffset.ofHours(1)));
    }

    @org.junit.jupiter.api.Test
    public void factory_parse_formatter_nullText() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            DateTimeFormatter f = DateTimeFormatter.ofPattern("y M d H m s");
            OffsetTime.parse((String) null, f);
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_parse_formatter_nullFormatter() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime.parse("ANY", null);
        });
    }

    //-----------------------------------------------------------------------
    // constructor via factory
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void constructor_nullTime() throws Throwable  {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime.of(null, OFFSET_PONE);
        });
    }

    @org.junit.jupiter.api.Test
    public void constructor_nullOffset() throws Throwable  {
        Assertions.assertThrows(NullPointerException.class, () -> {
           OffsetTime.of(LocalTime.of(11, 30, 0, 0), null);
        });
    }

    //-----------------------------------------------------------------------
    // basics
    //-----------------------------------------------------------------------
    
    Object[][] provider_sampleTimes() {
        return new Object[][] {
            {11, 30, 20, 500, OFFSET_PONE},
            {11, 0, 0, 0, OFFSET_PONE},
            {23, 59, 59, 999999999, OFFSET_PONE},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleTimes")
    public void test_get(int h, int m, int s, int n, ZoneOffset offset) {
        LocalTime localTime = LocalTime.of(h, m, s, n);
        OffsetTime a = OffsetTime.of(localTime, offset);

        ValueAssertions.assertValueEquals(a.toLocalTime(), localTime);
        ValueAssertions.assertValueEquals(a.getOffset(), offset);
        ValueAssertions.assertValueEquals(a.toString(), localTime.toString() + offset.toString());
        ValueAssertions.assertValueEquals(a.getHour(), localTime.getHour());
        ValueAssertions.assertValueEquals(a.getMinute(), localTime.getMinute());
        ValueAssertions.assertValueEquals(a.getSecond(), localTime.getSecond());
        ValueAssertions.assertValueEquals(a.getNano(), localTime.getNano());
    }

    //-----------------------------------------------------------------------
    // isSupported(TemporalField)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_isSupported_TemporalField() {
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported((TemporalField) null), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.NANO_OF_SECOND), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.NANO_OF_DAY), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.MICRO_OF_SECOND), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.MICRO_OF_DAY), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.MILLI_OF_SECOND), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.MILLI_OF_DAY), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.SECOND_OF_MINUTE), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.SECOND_OF_DAY), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.MINUTE_OF_HOUR), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.MINUTE_OF_DAY), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.HOUR_OF_AMPM), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.CLOCK_HOUR_OF_AMPM), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.HOUR_OF_DAY), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.CLOCK_HOUR_OF_DAY), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.AMPM_OF_DAY), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.DAY_OF_WEEK), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.ALIGNED_DAY_OF_WEEK_IN_MONTH), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.ALIGNED_DAY_OF_WEEK_IN_YEAR), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.DAY_OF_MONTH), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.DAY_OF_YEAR), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.EPOCH_DAY), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.ALIGNED_WEEK_OF_MONTH), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.ALIGNED_WEEK_OF_YEAR), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.MONTH_OF_YEAR), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.PROLEPTIC_MONTH), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.YEAR), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.YEAR_OF_ERA), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.ERA), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.INSTANT_SECONDS), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoField.OFFSET_SECONDS), true);
    }

    //-----------------------------------------------------------------------
    // isSupported(TemporalUnit)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_isSupported_TemporalUnit() {
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported((TemporalUnit) null), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.NANOS), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.MICROS), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.MILLIS), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.SECONDS), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.MINUTES), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.HOURS), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.HALF_DAYS), true);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.DAYS), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.WEEKS), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.MONTHS), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.YEARS), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.DECADES), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.CENTURIES), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.MILLENNIA), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.ERAS), false);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.isSupported(ChronoUnit.FOREVER), false);
    }

    //-----------------------------------------------------------------------
    // get(TemporalField)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_get_TemporalField() {
        OffsetTime test = OffsetTime.of(12, 30, 40, 987654321, OFFSET_PONE);
        ValueAssertions.assertValueEquals(test.get(ChronoField.HOUR_OF_DAY), 12);
        ValueAssertions.assertValueEquals(test.get(ChronoField.MINUTE_OF_HOUR), 30);
        ValueAssertions.assertValueEquals(test.get(ChronoField.SECOND_OF_MINUTE), 40);
        ValueAssertions.assertValueEquals(test.get(ChronoField.NANO_OF_SECOND), 987654321);
        ValueAssertions.assertValueEquals(test.get(ChronoField.HOUR_OF_AMPM), 0);
        ValueAssertions.assertValueEquals(test.get(ChronoField.AMPM_OF_DAY), 1);

        ValueAssertions.assertValueEquals(test.get(ChronoField.OFFSET_SECONDS), 3600);
    }

    @org.junit.jupiter.api.Test
    public void test_getLong_TemporalField() {
        OffsetTime test = OffsetTime.of(12, 30, 40, 987654321, OFFSET_PONE);
        ValueAssertions.assertValueEquals(test.getLong(ChronoField.HOUR_OF_DAY), 12);
        ValueAssertions.assertValueEquals(test.getLong(ChronoField.MINUTE_OF_HOUR), 30);
        ValueAssertions.assertValueEquals(test.getLong(ChronoField.SECOND_OF_MINUTE), 40);
        ValueAssertions.assertValueEquals(test.getLong(ChronoField.NANO_OF_SECOND), 987654321);
        ValueAssertions.assertValueEquals(test.getLong(ChronoField.HOUR_OF_AMPM), 0);
        ValueAssertions.assertValueEquals(test.getLong(ChronoField.AMPM_OF_DAY), 1);

        ValueAssertions.assertValueEquals(test.getLong(ChronoField.OFFSET_SECONDS), 3600);
    }

    //-----------------------------------------------------------------------
    // query(TemporalQuery)
    //-----------------------------------------------------------------------
    
    Object[][] data_query() {
        return new Object[][] {
                {TEST_11_30_59_500_PONE, TemporalQueries.chronology(), null},
                {TEST_11_30_59_500_PONE, TemporalQueries.zoneId(), null},
                {TEST_11_30_59_500_PONE, TemporalQueries.precision(), ChronoUnit.NANOS},
                {TEST_11_30_59_500_PONE, TemporalQueries.zone(), OFFSET_PONE},
                {TEST_11_30_59_500_PONE, TemporalQueries.offset(), OFFSET_PONE},
                {TEST_11_30_59_500_PONE, TemporalQueries.localDate(), null},
                {TEST_11_30_59_500_PONE, TemporalQueries.localTime(), LocalTime.of(11, 30, 59, 500)},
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
            TEST_11_30_59_500_PONE.query(null);
        });
    }

    //-----------------------------------------------------------------------
    // withOffsetSameLocal()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_withOffsetSameLocal() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.withOffsetSameLocal(OFFSET_PTWO);
        ValueAssertions.assertValueEquals(test.toLocalTime(), base.toLocalTime());
        ValueAssertions.assertValueEquals(test.getOffset(), OFFSET_PTWO);
    }

    @org.junit.jupiter.api.Test
    public void test_withOffsetSameLocal_noChange() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.withOffsetSameLocal(OFFSET_PONE);
        ValueAssertions.assertValueEquals(test, base);
    }

    @org.junit.jupiter.api.Test
    public void test_withOffsetSameLocal_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
            base.withOffsetSameLocal(null);
        });
    }

    //-----------------------------------------------------------------------
    // withOffsetSameInstant()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_withOffsetSameInstant() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.withOffsetSameInstant(OFFSET_PTWO);
        OffsetTime expected = OffsetTime.of(12, 30, 59, 0, OFFSET_PTWO);
        ValueAssertions.assertValueEquals(test, expected);
    }

    @org.junit.jupiter.api.Test
    public void test_withOffsetSameInstant_noChange() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.withOffsetSameInstant(OFFSET_PONE);
        ValueAssertions.assertValueEquals(test, base);
    }

    @org.junit.jupiter.api.Test
    public void test_withOffsetSameInstant_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
            base.withOffsetSameInstant(null);
        });
    }

    //-----------------------------------------------------------------------
    // adjustInto(Temporal)
    //-----------------------------------------------------------------------
    
    Object[][] data_adjustInto() {
        return new Object[][]{
                {OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), OffsetTime.of(LocalTime.of(1, 1, 1, 100), ZoneOffset.UTC), OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), null},
                {OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), OffsetTime.MAX, OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), null},
                {OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), OffsetTime.MIN, OffsetTime.of(LocalTime.of(23 , 5), OFFSET_PONE), null},
                {OffsetTime.MAX, OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), OffsetTime.of(OffsetTime.MAX.toLocalTime(), ZoneOffset.ofHours(-18)), null},
                {OffsetTime.MIN, OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), OffsetTime.of(OffsetTime.MIN.toLocalTime(), ZoneOffset.ofHours(18)), null},


                {OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), ZonedDateTime.of(LocalDateTime.of(2012, 3, 4, 1, 1, 1, 100), ZONE_GAZA), ZonedDateTime.of(LocalDateTime.of(2012, 3, 4, 23, 5), ZONE_GAZA), null},
                {OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), OffsetDateTime.of(LocalDateTime.of(2012, 3, 4, 1, 1, 1, 100), ZoneOffset.UTC), OffsetDateTime.of(LocalDateTime.of(2012, 3, 4, 23, 5), OFFSET_PONE), null},

                {OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), LocalDateTime.of(2012, 3, 4, 1, 1, 1, 100), null, DateTimeException.class},
                {OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), LocalDate.of(2210, 2, 2), null, DateTimeException.class},
                {OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), LocalTime.of(22, 3, 0), null, DateTimeException.class},
                {OffsetTime.of(LocalTime.of(23, 5), OFFSET_PONE), null, null, NullPointerException.class},

        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_adjustInto")
    public void test_adjustInto(OffsetTime test, Temporal temporal, Temporal expected, Class<?> expectedEx) {
        if (expectedEx == null) {
            Temporal result = test.adjustInto(temporal);
            ValueAssertions.assertValueEquals(result, expected);
        } else {
            try {
                Temporal result = test.adjustInto(temporal);
                Assertions.fail();
            } catch (Exception ex) {
                Assertions.assertTrue(expectedEx.isInstance(ex));
            }
        }
    }

    //-----------------------------------------------------------------------
    // with(WithAdjuster)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_with_adjustment() {
        final OffsetTime sample = OffsetTime.of(23, 5, 0, 0, OFFSET_PONE);
        TemporalAdjuster adjuster = new TemporalAdjuster() {
            @Override
            public Temporal adjustInto(Temporal dateTime) {
                return sample;
            }
        };
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.with(adjuster), sample);
    }

    @org.junit.jupiter.api.Test
    public void test_with_adjustment_LocalTime() {
        OffsetTime test = TEST_11_30_59_500_PONE.with(LocalTime.of(13, 30));
        ValueAssertions.assertValueEquals(test, OffsetTime.of(13, 30, 0, 0, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_with_adjustment_OffsetTime() {
        OffsetTime test = TEST_11_30_59_500_PONE.with(OffsetTime.of(13, 35, 0, 0, OFFSET_PTWO));
        ValueAssertions.assertValueEquals(test, OffsetTime.of(13, 35, 0, 0, OFFSET_PTWO));
    }

    @org.junit.jupiter.api.Test
    public void test_with_adjustment_ZoneOffset() {
        OffsetTime test = TEST_11_30_59_500_PONE.with(OFFSET_PTWO);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(11, 30, 59, 500, OFFSET_PTWO));
    }

    @org.junit.jupiter.api.Test
    public void test_with_adjustment_AmPm() {
        OffsetTime test = TEST_11_30_59_500_PONE.with(new TemporalAdjuster() {
            @Override
            public Temporal adjustInto(Temporal dateTime) {
                return dateTime.with(HOUR_OF_DAY, 23);
            }
        });
        ValueAssertions.assertValueEquals(test, OffsetTime.of(23, 30, 59, 500, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_with_adjustment_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TEST_11_30_59_500_PONE.with((TemporalAdjuster) null);
        });
    }

    //-----------------------------------------------------------------------
    // with(TemporalField, long)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_with_TemporalField() {
        OffsetTime test = OffsetTime.of(12, 30, 40, 987654321, OFFSET_PONE);
        ValueAssertions.assertValueEquals(test.with(ChronoField.HOUR_OF_DAY, 15), OffsetTime.of(15, 30, 40, 987654321, OFFSET_PONE));
        ValueAssertions.assertValueEquals(test.with(ChronoField.MINUTE_OF_HOUR, 50), OffsetTime.of(12, 50, 40, 987654321, OFFSET_PONE));
        ValueAssertions.assertValueEquals(test.with(ChronoField.SECOND_OF_MINUTE, 50), OffsetTime.of(12, 30, 50, 987654321, OFFSET_PONE));
        ValueAssertions.assertValueEquals(test.with(ChronoField.NANO_OF_SECOND, 12345), OffsetTime.of(12, 30, 40, 12345, OFFSET_PONE));
        ValueAssertions.assertValueEquals(test.with(ChronoField.HOUR_OF_AMPM, 6), OffsetTime.of(18, 30, 40, 987654321, OFFSET_PONE));
        ValueAssertions.assertValueEquals(test.with(ChronoField.AMPM_OF_DAY, 0), OffsetTime.of(0, 30, 40, 987654321, OFFSET_PONE));

        ValueAssertions.assertValueEquals(test.with(ChronoField.OFFSET_SECONDS, 7205), OffsetTime.of(12, 30, 40, 987654321, ZoneOffset.ofHoursMinutesSeconds(2, 0, 5)));
    }

    @org.junit.jupiter.api.Test
    public void test_with_TemporalField_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TEST_11_30_59_500_PONE.with((TemporalField) null, 0);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_with_TemporalField_invalidField() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            TEST_11_30_59_500_PONE.with(ChronoField.YEAR, 0);
        });
    }

    //-----------------------------------------------------------------------
    // withHour()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_withHour_normal() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.withHour(15);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(15, 30, 59, 0, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_withHour_noChange() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.withHour(11);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // withMinute()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_withMinute_normal() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.withMinute(15);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(11, 15, 59, 0, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_withMinute_noChange() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.withMinute(30);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // withSecond()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_withSecond_normal() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.withSecond(15);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(11, 30, 15, 0, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_withSecond_noChange() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.withSecond(59);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // withNano()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_withNanoOfSecond_normal() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 1, OFFSET_PONE);
        OffsetTime test = base.withNano(15);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(11, 30, 59, 15, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_withNanoOfSecond_noChange() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 1, OFFSET_PONE);
        OffsetTime test = base.withNano(1);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // truncatedTo(TemporalUnit)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_truncatedTo_normal() {
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.truncatedTo(NANOS), TEST_11_30_59_500_PONE);
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.truncatedTo(SECONDS), TEST_11_30_59_500_PONE.withNano(0));
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.truncatedTo(DAYS), TEST_11_30_59_500_PONE.with(LocalTime.MIDNIGHT));
    }

    @org.junit.jupiter.api.Test
    public void test_truncatedTo_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TEST_11_30_59_500_PONE.truncatedTo(null);
        });
    }

    //-----------------------------------------------------------------------
    // plus(PlusAdjuster)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_plus_PlusAdjuster() {
        MockSimplePeriod period = MockSimplePeriod.of(7, ChronoUnit.MINUTES);
        OffsetTime t = TEST_11_30_59_500_PONE.plus(period);
        ValueAssertions.assertValueEquals(t, OffsetTime.of(11, 37, 59, 500, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_plus_PlusAdjuster_noChange() {
        OffsetTime t = TEST_11_30_59_500_PONE.plus(MockSimplePeriod.of(0, SECONDS));
        ValueAssertions.assertValueEquals(t, TEST_11_30_59_500_PONE);
    }

    @org.junit.jupiter.api.Test
    public void test_plus_PlusAdjuster_zero() {
        OffsetTime t = TEST_11_30_59_500_PONE.plus(Period.ZERO);
        ValueAssertions.assertValueEquals(t, TEST_11_30_59_500_PONE);
    }

    @org.junit.jupiter.api.Test
    public void test_plus_PlusAdjuster_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TEST_11_30_59_500_PONE.plus((TemporalAmount) null);
        });
    }

    //-----------------------------------------------------------------------
    // plusHours()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_plusHours() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.plusHours(13);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(0, 30, 59, 0, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_plusHours_zero() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.plusHours(0);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // plusMinutes()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_plusMinutes() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.plusMinutes(30);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(12, 0, 59, 0, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_plusMinutes_zero() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.plusMinutes(0);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // plusSeconds()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_plusSeconds() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.plusSeconds(1);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(11, 31, 0, 0, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_plusSeconds_zero() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.plusSeconds(0);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // plusNanos()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_plusNanos() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.plusNanos(1);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(11, 30, 59, 1, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_plusNanos_zero() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.plusNanos(0);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // minus(MinusAdjuster)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_minus_MinusAdjuster() {
        MockSimplePeriod period = MockSimplePeriod.of(7, ChronoUnit.MINUTES);
        OffsetTime t = TEST_11_30_59_500_PONE.minus(period);
        ValueAssertions.assertValueEquals(t, OffsetTime.of(11, 23, 59, 500, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_minus_MinusAdjuster_noChange() {
        OffsetTime t = TEST_11_30_59_500_PONE.minus(MockSimplePeriod.of(0, SECONDS));
        ValueAssertions.assertValueEquals(t, TEST_11_30_59_500_PONE);
    }

    @org.junit.jupiter.api.Test
    public void test_minus_MinusAdjuster_zero() {
        OffsetTime t = TEST_11_30_59_500_PONE.minus(Period.ZERO);
        ValueAssertions.assertValueEquals(t, TEST_11_30_59_500_PONE);
    }

    @org.junit.jupiter.api.Test
    public void test_minus_MinusAdjuster_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            TEST_11_30_59_500_PONE.minus((TemporalAmount) null);
        });
    }

    //-----------------------------------------------------------------------
    // minusHours()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_minusHours() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.minusHours(-13);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(0, 30, 59, 0, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_minusHours_zero() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.minusHours(0);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // minusMinutes()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_minusMinutes() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.minusMinutes(50);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(10, 40, 59, 0, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_minusMinutes_zero() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.minusMinutes(0);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // minusSeconds()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_minusSeconds() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.minusSeconds(60);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(11, 29, 59, 0, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_minusSeconds_zero() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.minusSeconds(0);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // minusNanos()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_minusNanos() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.minusNanos(1);
        ValueAssertions.assertValueEquals(test, OffsetTime.of(11, 30, 58, 999999999, OFFSET_PONE));
    }

    @org.junit.jupiter.api.Test
    public void test_minusNanos_zero() {
        OffsetTime base = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
        OffsetTime test = base.minusNanos(0);
        ValueAssertions.assertValueEquals(test, base);
    }

    //-----------------------------------------------------------------------
    // until(Temporal, TemporalUnit)
    //-----------------------------------------------------------------------
    
    Object[][] data_untilUnit() {
        return new Object[][] {
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(13, 1, 1, 0, OFFSET_PONE), HALF_DAYS, 1},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(2, 1, 1, 0, OFFSET_PONE), HOURS, 1},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(2, 1, 1, 0, OFFSET_PONE), MINUTES, 60},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(2, 1, 1, 0, OFFSET_PONE), SECONDS, 3600},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(2, 1, 1, 0, OFFSET_PONE), MILLIS, 3600*1000},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(2, 1, 1, 0, OFFSET_PONE), MICROS, 3600*1000*1000L},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(2, 1, 1, 0, OFFSET_PONE), NANOS, 3600*1000*1000L*1000},

                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(14, 1, 1, 0, OFFSET_PTWO), HALF_DAYS, 1},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(3, 1, 1, 0, OFFSET_PTWO), HOURS, 1},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(3, 1, 1, 0, OFFSET_PTWO), MINUTES, 60},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(3, 1, 1, 0, OFFSET_PTWO), SECONDS, 3600},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(3, 1, 1, 0, OFFSET_PTWO), MILLIS, 3600*1000},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(3, 1, 1, 0, OFFSET_PTWO), MICROS, 3600*1000*1000L},
                {OffsetTime.of(1, 1, 1, 0, OFFSET_PONE), OffsetTime.of(3, 1, 1, 0, OFFSET_PTWO), NANOS, 3600*1000*1000L*1000},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_untilUnit")
    public void test_until_TemporalUnit(OffsetTime offsetTime1, OffsetTime offsetTime2, TemporalUnit unit, long expected) {
        long amount = offsetTime1.until(offsetTime2, unit);
        ValueAssertions.assertValueEquals(amount, expected);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_untilUnit")
    public void test_until_TemporalUnit_negated(OffsetTime offsetTime1, OffsetTime offsetTime2, TemporalUnit unit, long expected) {
        long amount = offsetTime2.until(offsetTime1, unit);
        ValueAssertions.assertValueEquals(amount, -expected);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_untilUnit")
    public void test_until_TemporalUnit_between(OffsetTime offsetTime1, OffsetTime offsetTime2, TemporalUnit unit, long expected) {
        long amount = unit.between(offsetTime1, offsetTime2);
        ValueAssertions.assertValueEquals(amount, expected);
    }

    @org.junit.jupiter.api.Test
    public void test_until_convertedType() {
        OffsetTime offsetTime = OffsetTime.of(1, 1, 1, 0, OFFSET_PONE);
        OffsetDateTime offsetDateTime = offsetTime.plusSeconds(3).atDate(LocalDate.of(1980, 2, 10));
        ValueAssertions.assertValueEquals(offsetTime.until(offsetDateTime, SECONDS), 3);
    }

    @org.junit.jupiter.api.Test
    public void test_until_invalidType() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            OffsetTime offsetTime = OffsetTime.of(1, 1, 1, 0, OFFSET_PONE);
            offsetTime.until(LocalDate.of(1980, 2, 10), SECONDS);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_until_invalidTemporalUnit() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            OffsetTime offsetTime1 = OffsetTime.of(1, 1, 1, 0, OFFSET_PONE);
            OffsetTime offsetTime2 = OffsetTime.of(2, 1, 1, 0, OFFSET_PONE);
            offsetTime1.until(offsetTime2, MONTHS);
        });
    }

    //-----------------------------------------------------------------------
    // format(DateTimeFormatter)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_format_formatter() {
        DateTimeFormatter f = DateTimeFormatter.ofPattern("H m s");
        String t = OffsetTime.of(11, 30, 0, 0, OFFSET_PONE).format(f);
        ValueAssertions.assertValueEquals(t, "11 30 0");
    }

    @org.junit.jupiter.api.Test
    public void test_format_formatter_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime.of(11, 30, 0, 0, OFFSET_PONE).format(null);
        });
    }

    //-----------------------------------------------------------------------
    // toEpochSecond()
    //-----------------------------------------------------------------------
    
    Object[][] provider_toEpochSecond() {
        return new Object[][] {
        {OffsetTime.of(0, 0, 0, 0, OFFSET_PTWO).toEpochSecond(LocalDate.of(1970, 1, 1)), -7200L},
        {OffsetTime.of(11, 30, 0, 0, OFFSET_MTWO).toEpochSecond(LocalDate.of(1995, 9, 27)), 812208600L},
        {OffsetTime.of(0, 0, 0, 0, OFFSET_PONE).toEpochSecond(LocalDate.of(1970, 1, 1)),
                Instant.ofEpochSecond(-3600).getEpochSecond()},
        {OffsetTime.of(11, 30, 0, 0, OFFSET_PTWO).toEpochSecond(LocalDate.of(1965, 12, 31)),
                Instant.ofEpochSecond(-126282600L).getEpochSecond()},
        {OffsetTime.of(11, 30, 0, 0, OFFSET_MTWO).toEpochSecond(LocalDate.of(1970, 1, 1)),
                OffsetDateTime.of(LocalDate.of(1970, 1, 1), LocalTime.of(11, 30), OFFSET_MTWO)
                              .toEpochSecond()},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_toEpochSecond")
    public void test_toEpochSecond(long actual, long expected) {
        ValueAssertions.assertValueEquals(actual, expected);
    }

    //-----------------------------------------------------------------------
    // compareTo()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_compareTo_time() {
        OffsetTime a = OffsetTime.of(11, 29, 0, 0, OFFSET_PONE);
        OffsetTime b = OffsetTime.of(11, 30, 0, 0, OFFSET_PONE);  // a is before b due to time
        ValueAssertions.assertValueEquals(a.compareTo(b) < 0, true);
        ValueAssertions.assertValueEquals(b.compareTo(a) > 0, true);
        ValueAssertions.assertValueEquals(a.compareTo(a) == 0, true);
        ValueAssertions.assertValueEquals(b.compareTo(b) == 0, true);
        ValueAssertions.assertValueEquals(convertInstant(a).compareTo(convertInstant(b)) < 0, true);
    }

    @org.junit.jupiter.api.Test
    public void test_compareTo_offset() {
        OffsetTime a = OffsetTime.of(11, 30, 0, 0, OFFSET_PTWO);
        OffsetTime b = OffsetTime.of(11, 30, 0, 0, OFFSET_PONE);  // a is before b due to offset
        ValueAssertions.assertValueEquals(a.compareTo(b) < 0, true);
        ValueAssertions.assertValueEquals(b.compareTo(a) > 0, true);
        ValueAssertions.assertValueEquals(a.compareTo(a) == 0, true);
        ValueAssertions.assertValueEquals(b.compareTo(b) == 0, true);
        ValueAssertions.assertValueEquals(convertInstant(a).compareTo(convertInstant(b)) < 0, true);
    }

    @org.junit.jupiter.api.Test
    public void test_compareTo_both() {
        OffsetTime a = OffsetTime.of(11, 50, 0, 0, OFFSET_PTWO);
        OffsetTime b = OffsetTime.of(11, 20, 0, 0, OFFSET_PONE);  // a is before b on instant scale
        ValueAssertions.assertValueEquals(a.compareTo(b) < 0, true);
        ValueAssertions.assertValueEquals(b.compareTo(a) > 0, true);
        ValueAssertions.assertValueEquals(a.compareTo(a) == 0, true);
        ValueAssertions.assertValueEquals(b.compareTo(b) == 0, true);
        ValueAssertions.assertValueEquals(convertInstant(a).compareTo(convertInstant(b)) < 0, true);
    }

    @org.junit.jupiter.api.Test
    public void test_compareTo_bothNearStartOfDay() {
        OffsetTime a = OffsetTime.of(0, 10, 0, 0, OFFSET_PONE);
        OffsetTime b = OffsetTime.of(2, 30, 0, 0, OFFSET_PTWO);  // a is before b on instant scale
        ValueAssertions.assertValueEquals(a.compareTo(b) < 0, true);
        ValueAssertions.assertValueEquals(b.compareTo(a) > 0, true);
        ValueAssertions.assertValueEquals(a.compareTo(a) == 0, true);
        ValueAssertions.assertValueEquals(b.compareTo(b) == 0, true);
        ValueAssertions.assertValueEquals(convertInstant(a).compareTo(convertInstant(b)) < 0, true);
    }

    @org.junit.jupiter.api.Test
    public void test_compareTo_hourDifference() {
        OffsetTime a = OffsetTime.of(10, 0, 0, 0, OFFSET_PONE);
        OffsetTime b = OffsetTime.of(11, 0, 0, 0, OFFSET_PTWO);  // a is before b despite being same time-line time
        ValueAssertions.assertValueEquals(a.compareTo(b) < 0, true);
        ValueAssertions.assertValueEquals(b.compareTo(a) > 0, true);
        ValueAssertions.assertValueEquals(a.compareTo(a) == 0, true);
        ValueAssertions.assertValueEquals(b.compareTo(b) == 0, true);
        ValueAssertions.assertValueEquals(convertInstant(a).compareTo(convertInstant(b)) == 0, true);
    }

    @org.junit.jupiter.api.Test
    public void test_compareTo_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime a = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
            a.compareTo(null);
        });
    }

    @org.junit.jupiter.api.Test
    @SuppressWarnings({"unchecked", "rawtypes"})
    public void compareToNonOffsetTime() {
        Assertions.assertThrows(ClassCastException.class, () -> {
           Comparable c = TEST_11_30_59_500_PONE;
           c.compareTo(new Object());
        });
    }

    private Instant convertInstant(OffsetTime ot) {
        return DATE.atTime(ot.toLocalTime()).toInstant(ot.getOffset());
    }

    //-----------------------------------------------------------------------
    // isAfter() / isBefore() / isEqual()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_isBeforeIsAfterIsEqual1() {
        OffsetTime a = OffsetTime.of(11, 30, 58, 0, OFFSET_PONE);
        OffsetTime b = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);  // a is before b due to time
        ValueAssertions.assertValueEquals(a.isBefore(b), true);
        ValueAssertions.assertValueEquals(a.isEqual(b), false);
        ValueAssertions.assertValueEquals(a.isAfter(b), false);

        ValueAssertions.assertValueEquals(b.isBefore(a), false);
        ValueAssertions.assertValueEquals(b.isEqual(a), false);
        ValueAssertions.assertValueEquals(b.isAfter(a), true);

        ValueAssertions.assertValueEquals(a.isBefore(a), false);
        ValueAssertions.assertValueEquals(b.isBefore(b), false);

        ValueAssertions.assertValueEquals(a.isEqual(a), true);
        ValueAssertions.assertValueEquals(b.isEqual(b), true);

        ValueAssertions.assertValueEquals(a.isAfter(a), false);
        ValueAssertions.assertValueEquals(b.isAfter(b), false);
    }

    @org.junit.jupiter.api.Test
    public void test_isBeforeIsAfterIsEqual1nanos() {
        OffsetTime a = OffsetTime.of(11, 30, 59, 3, OFFSET_PONE);
        OffsetTime b = OffsetTime.of(11, 30, 59, 4, OFFSET_PONE);  // a is before b due to time
        ValueAssertions.assertValueEquals(a.isBefore(b), true);
        ValueAssertions.assertValueEquals(a.isEqual(b), false);
        ValueAssertions.assertValueEquals(a.isAfter(b), false);

        ValueAssertions.assertValueEquals(b.isBefore(a), false);
        ValueAssertions.assertValueEquals(b.isEqual(a), false);
        ValueAssertions.assertValueEquals(b.isAfter(a), true);

        ValueAssertions.assertValueEquals(a.isBefore(a), false);
        ValueAssertions.assertValueEquals(b.isBefore(b), false);

        ValueAssertions.assertValueEquals(a.isEqual(a), true);
        ValueAssertions.assertValueEquals(b.isEqual(b), true);

        ValueAssertions.assertValueEquals(a.isAfter(a), false);
        ValueAssertions.assertValueEquals(b.isAfter(b), false);
    }

    @org.junit.jupiter.api.Test
    public void test_isBeforeIsAfterIsEqual2() {
        OffsetTime a = OffsetTime.of(11, 30, 59, 0, OFFSET_PTWO);
        OffsetTime b = OffsetTime.of(11, 30, 58, 0, OFFSET_PONE);  // a is before b due to offset
        ValueAssertions.assertValueEquals(a.isBefore(b), true);
        ValueAssertions.assertValueEquals(a.isEqual(b), false);
        ValueAssertions.assertValueEquals(a.isAfter(b), false);

        ValueAssertions.assertValueEquals(b.isBefore(a), false);
        ValueAssertions.assertValueEquals(b.isEqual(a), false);
        ValueAssertions.assertValueEquals(b.isAfter(a), true);

        ValueAssertions.assertValueEquals(a.isBefore(a), false);
        ValueAssertions.assertValueEquals(b.isBefore(b), false);

        ValueAssertions.assertValueEquals(a.isEqual(a), true);
        ValueAssertions.assertValueEquals(b.isEqual(b), true);

        ValueAssertions.assertValueEquals(a.isAfter(a), false);
        ValueAssertions.assertValueEquals(b.isAfter(b), false);
    }

    @org.junit.jupiter.api.Test
    public void test_isBeforeIsAfterIsEqual2nanos() {
        OffsetTime a = OffsetTime.of(11, 30, 59, 4, ZoneOffset.ofTotalSeconds(OFFSET_PONE.getTotalSeconds() + 1));
        OffsetTime b = OffsetTime.of(11, 30, 59, 3, OFFSET_PONE);  // a is before b due to offset
        ValueAssertions.assertValueEquals(a.isBefore(b), true);
        ValueAssertions.assertValueEquals(a.isEqual(b), false);
        ValueAssertions.assertValueEquals(a.isAfter(b), false);

        ValueAssertions.assertValueEquals(b.isBefore(a), false);
        ValueAssertions.assertValueEquals(b.isEqual(a), false);
        ValueAssertions.assertValueEquals(b.isAfter(a), true);

        ValueAssertions.assertValueEquals(a.isBefore(a), false);
        ValueAssertions.assertValueEquals(b.isBefore(b), false);

        ValueAssertions.assertValueEquals(a.isEqual(a), true);
        ValueAssertions.assertValueEquals(b.isEqual(b), true);

        ValueAssertions.assertValueEquals(a.isAfter(a), false);
        ValueAssertions.assertValueEquals(b.isAfter(b), false);
    }

    @org.junit.jupiter.api.Test
    public void test_isBeforeIsAfterIsEqual_instantComparison() {
        OffsetTime a = OffsetTime.of(11, 30, 59, 0, OFFSET_PTWO);
        OffsetTime b = OffsetTime.of(10, 30, 59, 0, OFFSET_PONE);  // a is same instant as b
        ValueAssertions.assertValueEquals(a.isBefore(b), false);
        ValueAssertions.assertValueEquals(a.isEqual(b), true);
        ValueAssertions.assertValueEquals(a.isAfter(b), false);

        ValueAssertions.assertValueEquals(b.isBefore(a), false);
        ValueAssertions.assertValueEquals(b.isEqual(a), true);
        ValueAssertions.assertValueEquals(b.isAfter(a), false);

        ValueAssertions.assertValueEquals(a.isBefore(a), false);
        ValueAssertions.assertValueEquals(b.isBefore(b), false);

        ValueAssertions.assertValueEquals(a.isEqual(a), true);
        ValueAssertions.assertValueEquals(b.isEqual(b), true);

        ValueAssertions.assertValueEquals(a.isAfter(a), false);
        ValueAssertions.assertValueEquals(b.isAfter(b), false);
    }

    @org.junit.jupiter.api.Test
    public void test_isBefore_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime a = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
            a.isBefore(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_isAfter_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime a = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
            a.isAfter(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_isEqual_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            OffsetTime a = OffsetTime.of(11, 30, 59, 0, OFFSET_PONE);
            a.isEqual(null);
        });
    }

    //-----------------------------------------------------------------------
    // equals() / hashCode()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleTimes")
    public void test_equals_true(int h, int m, int s, int n, ZoneOffset ignored) {
        OffsetTime a = OffsetTime.of(h, m, s, n, OFFSET_PONE);
        OffsetTime b = OffsetTime.of(h, m, s, n, OFFSET_PONE);
        ValueAssertions.assertValueEquals(a.equals(b), true);
        ValueAssertions.assertValueEquals(a.hashCode() == b.hashCode(), true);
    }
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleTimes")
    public void test_equals_false_hour_differs(int h, int m, int s, int n, ZoneOffset ignored) {
        h = (h == 23 ? 22 : h);
        OffsetTime a = OffsetTime.of(h, m, s, n, OFFSET_PONE);
        OffsetTime b = OffsetTime.of(h + 1, m, s, n, OFFSET_PONE);
        ValueAssertions.assertValueEquals(a.equals(b), false);
    }
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleTimes")
    public void test_equals_false_minute_differs(int h, int m, int s, int n, ZoneOffset ignored) {
        m = (m == 59 ? 58 : m);
        OffsetTime a = OffsetTime.of(h, m, s, n, OFFSET_PONE);
        OffsetTime b = OffsetTime.of(h, m + 1, s, n, OFFSET_PONE);
        ValueAssertions.assertValueEquals(a.equals(b), false);
    }
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleTimes")
    public void test_equals_false_second_differs(int h, int m, int s, int n, ZoneOffset ignored) {
        s = (s == 59 ? 58 : s);
        OffsetTime a = OffsetTime.of(h, m, s, n, OFFSET_PONE);
        OffsetTime b = OffsetTime.of(h, m, s + 1, n, OFFSET_PONE);
        ValueAssertions.assertValueEquals(a.equals(b), false);
    }
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleTimes")
    public void test_equals_false_nano_differs(int h, int m, int s, int n, ZoneOffset ignored) {
        n = (n == 999999999 ? 999999998 : n);
        OffsetTime a = OffsetTime.of(h, m, s, n, OFFSET_PONE);
        OffsetTime b = OffsetTime.of(h, m, s, n + 1, OFFSET_PONE);
        ValueAssertions.assertValueEquals(a.equals(b), false);
    }
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleTimes")
    public void test_equals_false_offset_differs(int h, int m, int s, int n, ZoneOffset ignored) {
        OffsetTime a = OffsetTime.of(h, m, s, n, OFFSET_PONE);
        OffsetTime b = OffsetTime.of(h, m, s, n, OFFSET_PTWO);
        ValueAssertions.assertValueEquals(a.equals(b), false);
    }

    @org.junit.jupiter.api.Test
    public void test_equals_itself_true() {
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.equals(TEST_11_30_59_500_PONE), true);
    }

    @org.junit.jupiter.api.Test
    public void test_equals_string_false() {
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.equals("2007-07-15"), false);
    }

    @org.junit.jupiter.api.Test
    public void test_equals_null_false() {
        ValueAssertions.assertValueEquals(TEST_11_30_59_500_PONE.equals(null), false);
    }

    //-----------------------------------------------------------------------
    // toString()
    //-----------------------------------------------------------------------
    
    Object[][] provider_sampleToString() {
        return new Object[][] {
            {11, 30, 59, 0, "Z", "11:30:59Z"},
            {11, 30, 59, 0, "+01:00", "11:30:59+01:00"},
            {11, 30, 59, 999000000, "Z", "11:30:59.999Z"},
            {11, 30, 59, 999000000, "+01:00", "11:30:59.999+01:00"},
            {11, 30, 59, 999000, "Z", "11:30:59.000999Z"},
            {11, 30, 59, 999000, "+01:00", "11:30:59.000999+01:00"},
            {11, 30, 59, 999, "Z", "11:30:59.000000999Z"},
            {11, 30, 59, 999, "+01:00", "11:30:59.000000999+01:00"},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider_sampleToString")
    public void test_toString(int h, int m, int s, int n, String offsetId, String expected) {
        OffsetTime t = OffsetTime.of(h, m, s, n, ZoneOffset.of(offsetId));
        String str = t.toString();
        ValueAssertions.assertValueEquals(str, expected);
    }

}
