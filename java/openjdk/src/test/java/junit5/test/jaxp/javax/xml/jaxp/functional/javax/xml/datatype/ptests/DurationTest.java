/*
 * Copyright (c) 1999, 2024, Oracle and/or its affiliates. All rights reserved.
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

package javax.xml.datatype.ptests;

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import static javax.xml.datatype.DatatypeConstants.DAYS;
import static javax.xml.datatype.DatatypeConstants.HOURS;
import static javax.xml.datatype.DatatypeConstants.MINUTES;
import static javax.xml.datatype.DatatypeConstants.MONTHS;
import static javax.xml.datatype.DatatypeConstants.SECONDS;
import static javax.xml.datatype.DatatypeConstants.YEARS;

import java.math.BigDecimal;
import java.math.BigInteger;
import java.util.Calendar;
import java.util.function.Function;

import javax.xml.datatype.DatatypeConfigurationException;
import javax.xml.datatype.DatatypeConstants;
import javax.xml.datatype.DatatypeFactory;
import javax.xml.datatype.Duration;
import javax.xml.namespace.QName;





/*
 * @test
 * @library /javax/xml/jaxp/libs
 * @run testng/othervm javax.xml.datatype.ptests.DurationTest
 * @summary Class containing the test cases for Duration.
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class DurationTest {

    private DatatypeFactory datatypeFactory;

    /*
     * Setup.
     */
    @org.junit.jupiter.api.BeforeAll
    public void setup() throws DatatypeConfigurationException {
        datatypeFactory = DatatypeFactory.newInstance();
    }

    
    public Object[][] getLegalNumberDuration() {
        return new Object[][] {
                // is positive, year, month, day, hour, minute, second
                { true, 1, 1, 1, 1, 1, 1 },
                { false, 1, 1, 1, 1, 1, 1 },
                { true, 1, 0, 0, 0, 0, 0 },
                { false, 1, 0, 0, 0, 0, 0 }
        };
    }

    /*
     * Test for constructor Duration(boolean isPositive,int years,int months,
     * int days,int hours,int minutes,int seconds).
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getLegalNumberDuration")
    public void checkNumberDurationPos(boolean isPositive, int years, int months, int days, int hours, int minutes, int seconds) {
        datatypeFactory.newDuration(isPositive, years, months, days, hours, minutes, seconds);
    }

    
    public Object[][] getIllegalNumberDuration() {
        return new Object[][] {
                // is positive, year, month, day, hour, minute, second
                { true, 1, 1, -1, 1, 1, 1 },
                { false, 1, 1, -1, 1, 1, 1 },
                { true, undef, undef, undef, undef, undef, undef },
                { false, undef, undef, undef, undef, undef, undef }
        };
    }

    /*
     * Test for constructor Duration(boolean isPositive,int years,int months,
     * int days,int hours,int minutes,int seconds), if any of the fields is
     * negative should throw IllegalArgumentException.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getIllegalNumberDuration")
    public void checkDurationNumberNeg(boolean isPositive, int years, int months, int days, int hours, int minutes, int seconds) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            datatypeFactory.newDuration(isPositive, years, months, days, hours, minutes, seconds);
        });
    }

    
    public Object[][] getLegalBigIntegerDuration() {
        return new Object[][] {
                // is positive, year, month, day, hour, minute, second
                { true, zero, zero, zero, zero, zero, new BigDecimal(zero) },
                { false, zero, zero, zero, zero, zero, new BigDecimal(zero) },
                { true, one, one, one, one, one, new BigDecimal(one) },
                { false, one, one, one, one, one, new BigDecimal(one) },
                { true, null, null, null, null, null, new BigDecimal(one) },
                { false, null, null, null, null, null, new BigDecimal(one) } };
    }

    /*
     * Test for constructor Duration(boolean isPositive,BigInteger
     * years,BigInteger months, BigInteger days,BigInteger hours,BigInteger
     * minutes,BigDecimal seconds).
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getLegalBigIntegerDuration")
    public void checkBigIntegerDurationPos(boolean isPositive, BigInteger years, BigInteger months, BigInteger days, BigInteger hours, BigInteger minutes,
            BigDecimal seconds) {
        datatypeFactory.newDuration(isPositive, years, months, days, hours, minutes, seconds);
    }

    
    public Object[][] getIllegalBigIntegerDuration() {
        return new Object[][] {
                // is positive, year, month, day, hour, minute, second
                { true, null, null, null, null, null, null },
                { false, null, null, null, null, null, null }
        };
    }

    /*
     * Test for constructor Duration(boolean isPositive,BigInteger
     * years,BigInteger months, BigInteger days,BigInteger hours,BigInteger
     * minutes,BigDecimal seconds), if all the fields are null should throw
     * IllegalArgumentException.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getIllegalBigIntegerDuration")
    public void checkBigIntegerDurationNeg(boolean isPositive, BigInteger years, BigInteger months, BigInteger days, BigInteger hours, BigInteger minutes,
            BigDecimal seconds) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            datatypeFactory.newDuration(isPositive, years, months, days, hours, minutes, seconds);
        });
    }

    
    public Object[][] getLegalMilliSecondDuration() {
        return new Object[][] { { 1000000 }, { 0 }, { Long.MAX_VALUE }, { Long.MIN_VALUE }

        };
    }

    /*
     * Test for constructor Duration(long durationInMilliSeconds)
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getLegalMilliSecondDuration")
    public void checkMilliSecondDuration(long millisec) {
        datatypeFactory.newDuration(millisec);
    }

    
    public Object[][] getLegalLexicalDuration() {
        return new Object[][] { { "P1Y1M1DT1H1M1S" }, { "-P1Y1M1DT1H1M1S" } };
    }

    /*
     * Test for constructor Duration(java.lang.String lexicalRepresentation)
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getLegalLexicalDuration")
    public void checkLexicalDurationPos(String lexRepresentation) {
        datatypeFactory.newDuration(lexRepresentation);
    }

    
    public Object[][] getIllegalLexicalDuration() {
        return new Object[][] {
                { null },
                { "P1Y1M1DT1H1M1S " },
                { " P1Y1M1DT1H1M1S" },
                { "X1Y1M1DT1H1M1S" },
                { "" },
                { "P1Y2MT" } // The designator 'T' shall be absent if all of the time items are absent in "PnYnMnDTnHnMnS"
        };
    }

    /*
     * Test for constructor Duration(java.lang.String lexicalRepresentation),
     * null should throw NullPointerException, invalid lex should throw
     * IllegalArgumentException
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getIllegalLexicalDuration")
    public void checkLexicalDurationNeg(String lexRepresentation) {
        Throwable thrown = Assertions.assertThrows(Throwable.class, () -> {
            datatypeFactory.newDuration(lexRepresentation);
        });
        Assertions.assertTrue(NullPointerException.class.isInstance(thrown) || IllegalArgumentException.class.isInstance(thrown));
    }

    
    public Object[][] getEqualDurations() {
        return new Object[][] { { "P1Y1M1DT1H1M1S", "P1Y1M1DT1H1M1S" } };
    }

    /*
     * Test for compare() both durations valid and equal.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getEqualDurations")
    public void checkDurationEqual(String lexRepresentation1, String lexRepresentation2) {
        Duration duration1 = datatypeFactory.newDuration(lexRepresentation1);
        Duration duration2 = datatypeFactory.newDuration(lexRepresentation2);
        Assertions.assertTrue(duration1.equals(duration2));
    }

    
    public Object[][] getGreaterDuration() {
        return new Object[][] {
                { "P1Y1M1DT1H1M2S", "P1Y1M1DT1H1M1S" },
                { "P1Y1M1DT1H1M1S", "-P1Y1M1DT1H1M2S" },
                { "P1Y1M1DT1H1M2S", "-P1Y1M1DT1H1M1S" },
                { "-P1Y1M1DT1H1M1S", "-P1Y1M1DT1H1M2S" }, };
    }

    /*
     * Test for compare() both durations valid and lhs > rhs.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getGreaterDuration")
    public void checkDurationCompare(String lexRepresentation1, String lexRepresentation2) {
        Duration duration1 = datatypeFactory.newDuration(lexRepresentation1);
        Duration duration2 = datatypeFactory.newDuration(lexRepresentation2);
        Assertions.assertTrue(duration1.compare(duration2) == DatatypeConstants.GREATER);
    }

    
    public Object[][] getNotEqualDurations() {
        return new Object[][] {
                { "P1Y1M1DT1H1M1S", "-P1Y1M1DT1H1M1S" },
                { "P2Y1M1DT1H1M1S", "P1Y1M1DT1H1M1S" } };
    }

    /*
     * Test for equals() both durations valid and lhs not equals rhs.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getNotEqualDurations")
    public void checkDurationNotEqual(String lexRepresentation1, String lexRepresentation2) {
        Duration duration1 = datatypeFactory.newDuration(lexRepresentation1);
        Duration duration2 = datatypeFactory.newDuration(lexRepresentation2);
        ValueAssertions.assertValueNotEquals(duration1, duration2);
    }

    
    public Object[][] getDurationAndSign() {
        return new Object[][] {
                { "P0Y0M0DT0H0M0S", 0 },
                { "P1Y0M0DT0H0M0S", 1 },
                { "-P1Y0M0DT0H0M0S", -1 } };
    }

    /*
     * Test for Duration.getSign().
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getDurationAndSign")
    public void checkDurationSign(String lexRepresentation, int sign) {
        Duration duration = datatypeFactory.newDuration(lexRepresentation);
        ValueAssertions.assertValueEquals(duration.getSign(), sign);
    }

    /*
     * Test for Duration.negate().
     */
    @org.junit.jupiter.api.Test
    public void checkDurationNegate() {
        Duration durationPos = datatypeFactory.newDuration("P1Y0M0DT0H0M0S");
        Duration durationNeg = datatypeFactory.newDuration("-P1Y0M0DT0H0M0S");

        ValueAssertions.assertValueEquals(durationPos.negate(), durationNeg);
        ValueAssertions.assertValueEquals(durationNeg.negate(), durationPos);
        ValueAssertions.assertValueEquals(durationPos.negate().negate(), durationPos);

    }

    /*
     * Test for Duration.isShorterThan(Duration) and
     * Duration.isLongerThan(Duration).
     */
    @org.junit.jupiter.api.Test
    public void checkDurationShorterLonger() {
        Duration shorter = datatypeFactory.newDuration("P1Y1M1DT1H1M1S");
        Duration longer = datatypeFactory.newDuration("P2Y1M1DT1H1M1S");

        Assertions.assertTrue(shorter.isShorterThan(longer));
        Assertions.assertFalse(longer.isShorterThan(shorter));
        Assertions.assertFalse(shorter.isShorterThan(shorter));

        Assertions.assertTrue(longer.isLongerThan(shorter));
        Assertions.assertFalse(shorter.isLongerThan(longer));
        Assertions.assertFalse(shorter.isLongerThan(shorter));
    }

    /*
     * Test for Duration.isSet().
     */
    @org.junit.jupiter.api.Test
    public void checkDurationIsSet() {
        Duration duration1 = datatypeFactory.newDuration(true, 1, 1, 1, 1, 1, 1);
        Duration duration2 = datatypeFactory.newDuration(true, 0, 0, 0, 0, 0, 0);

        Assertions.assertTrue(duration1.isSet(YEARS));
        Assertions.assertTrue(duration1.isSet(MONTHS));
        Assertions.assertTrue(duration1.isSet(DAYS));
        Assertions.assertTrue(duration1.isSet(HOURS));
        Assertions.assertTrue(duration1.isSet(MINUTES));
        Assertions.assertTrue(duration1.isSet(SECONDS));

        Assertions.assertTrue(duration2.isSet(YEARS));
        Assertions.assertTrue(duration2.isSet(MONTHS));
        Assertions.assertTrue(duration2.isSet(DAYS));
        Assertions.assertTrue(duration2.isSet(HOURS));
        Assertions.assertTrue(duration2.isSet(MINUTES));
        Assertions.assertTrue(duration2.isSet(SECONDS));

        Duration duration66 = datatypeFactory.newDuration(true, null, null, zero, null, null, null);
        Assertions.assertFalse(duration66.isSet(YEARS));
        Assertions.assertFalse(duration66.isSet(MONTHS));
        Assertions.assertFalse(duration66.isSet(HOURS));
        Assertions.assertFalse(duration66.isSet(MINUTES));
        Assertions.assertFalse(duration66.isSet(SECONDS));

        Duration duration3 = datatypeFactory.newDuration("P1D");
        Assertions.assertFalse(duration3.isSet(YEARS));
        Assertions.assertFalse(duration3.isSet(MONTHS));
        Assertions.assertFalse(duration3.isSet(HOURS));
        Assertions.assertFalse(duration3.isSet(MINUTES));
        Assertions.assertFalse(duration3.isSet(SECONDS));
    }

    /*
     * Test Duration.isSet(Field) throws NPE if the field parameter is null.
     */
    @org.junit.jupiter.api.Test
    public void checkDurationIsSetNeg() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Duration duration = datatypeFactory.newDuration(true, 0, 0, 0, 0, 0, 0);
            duration.isSet(null);
        });
    }

    /*
     * Test for -getField(DatatypeConstants.Field) DatatypeConstants.Field is
     * null - throws NPE.
     */
    @org.junit.jupiter.api.Test
    public void checkDurationGetFieldNeg() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Duration duration67 = datatypeFactory.newDuration("P1Y1M1DT1H1M1S");
            duration67.getField(null);
        });
    }

    
    public Object[][] getDurationAndFields() {
        return new Object[][] {
                { "P1Y1M1DT1H1M1S", one, one, one, one, one, new BigDecimal(one) },
                { "PT1M", null, null, null, null, one, null },
                { "P1M", null, one, null, null, null, null } };
    }

    /*
     * Test for Duration.getField(DatatypeConstants.Field).
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getDurationAndFields")
    public void checkDurationGetField(String lexRepresentation, BigInteger years, BigInteger months, BigInteger days, BigInteger hours, BigInteger minutes,
            BigDecimal seconds) {
        Duration duration = datatypeFactory.newDuration(lexRepresentation);

        ValueAssertions.assertValueEquals(duration.getField(YEARS), years);
        ValueAssertions.assertValueEquals(duration.getField(MONTHS), months);
        ValueAssertions.assertValueEquals(duration.getField(DAYS), days);
        ValueAssertions.assertValueEquals(duration.getField(HOURS), hours);
        ValueAssertions.assertValueEquals(duration.getField(MINUTES), minutes);
        ValueAssertions.assertValueEquals(duration.getField(SECONDS), seconds);
    }

    
    public Object[][] getNumberAndString() {
        return new Object[][] {
                // is positive, year, month, day, hour, minute, second, lexical
                { true, 1, 1, 1, 1, 1, 1, "P1Y1M1DT1H1M1S" },
                { false, 1, 1, 1, 1, 1, 1, "-P1Y1M1DT1H1M1S" },
                { true, 0, 0, 0, 0, 0, 0, "P0Y0M0DT0H0M0S" },
                { false, 0, 0, 0, 0, 0, 0, "P0Y0M0DT0H0M0S" }
        };
    }

    /*
     * Test for - toString().
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getNumberAndString")
    public void checkDurationToString(boolean isPositive, int years, int months, int days, int hours, int minutes, int seconds, String lexical) {
        Duration duration = datatypeFactory.newDuration(isPositive,  years,  months,  days,  hours,  minutes,  seconds);
        ValueAssertions.assertValueEquals(duration.toString(), lexical);

        ValueAssertions.assertValueEquals(datatypeFactory.newDuration(duration.toString()), duration);
    }

    
    public Object[][] getDurationAndField() {
        Function<Duration, Integer> getyears = duration -> duration.getYears();
        Function<Duration, Integer> getmonths = duration -> duration.getMonths();
        Function<Duration, Integer> getdays = duration -> duration.getDays();
        Function<Duration, Integer> gethours = duration -> duration.getHours();
        Function<Duration, Integer> getminutes = duration -> duration.getMinutes();
        Function<Duration, Integer> getseconds = duration -> duration.getSeconds();
        return new Object[][] {
                { "P1Y1M1DT1H1M1S", getyears, 1 },
                { "P1M1DT1H1M1S", getyears, 0 },
                { "P1Y1M1DT1H1M1S", getmonths, 1 },
                { "P1Y1DT1H1M1S", getmonths, 0 },
                { "P1Y1M1DT1H1M1S", getdays, 1 },
                { "P1Y1MT1H1M1S", getdays, 0 },
                { "P1Y1M1DT1H1M1S", gethours, 1 },
                { "P1Y1M1DT1M1S", gethours, 0 },
                { "P1Y1M1DT1H1M1S", getminutes, 1 },
                { "P1Y1M1DT1H1S", getminutes, 0 },
                { "P1Y1M1DT1H1M1S", getseconds, 1 },
                { "P1Y1M1DT1H1M", getseconds, 0 },
                { "P1Y1M1DT1H1M100000000S", getseconds, 100000000 }, };
    }

    /*
     * Test for Duration.getYears(), getMonths(), etc.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getDurationAndField")
    public void checkDurationGetOneField(String lexRepresentation, Function<Duration, Integer> getter, int value) {
        Duration duration = datatypeFactory.newDuration(lexRepresentation);
        ValueAssertions.assertValueEquals(getter.apply(duration).intValue(), value);
    }

    /*
     * Test for - getField(SECONDS)
     */
    @org.junit.jupiter.api.Test
    public void checkDurationGetSecondsField() {
        Duration duration85 = datatypeFactory.newDuration("P1Y1M1DT1H1M100000000S");
        ValueAssertions.assertValueEquals((duration85.getField(SECONDS)).intValue(), 100000000);
    }

    /*
     * getTimeInMillis(java.util.Calendar startInstant) returns milliseconds
     * between startInstant and startInstant plus this Duration.
     */
    @org.junit.jupiter.api.Test
    public void checkDurationGetTimeInMillis() {
        Duration duration86 = datatypeFactory.newDuration("PT1M1S");
        Calendar calendar86 = Calendar.getInstance();
        ValueAssertions.assertValueEquals(duration86.getTimeInMillis(calendar86), 61000);
    }

    /*
     * getTimeInMillis(java.util.Calendar startInstant) returns milliseconds
     * between startInstant and startInstant plus this Duration throws NPE if
     * startInstant parameter is null.
     */
    @org.junit.jupiter.api.Test
    public void checkDurationGetTimeInMillisNeg() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Duration duration87 = datatypeFactory.newDuration("PT1M1S");
            Calendar calendar87 = null;
            duration87.getTimeInMillis(calendar87);
        });
    }

    
    public Object[][] getDurationsForHash() {
        return new Object[][] {
                { "P1Y1M1DT1H1M1S", "P1Y1M1DT1H1M1S" },
                { "P1D", "PT24H" },
                { "PT1H", "PT60M" },
                { "PT1M", "PT60S" },
                { "P1Y", "P12M" } };
    }

    /*
     * Test for Duration.hashcode(). hashcode() should return same value for
     * some equal durations.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getDurationsForHash")
    public void checkDurationHashCode(String lexRepresentation1, String lexRepresentation2) {
        Duration duration1 = datatypeFactory.newDuration(lexRepresentation1);
        Duration duration2 = datatypeFactory.newDuration(lexRepresentation2);
        int hash1 = duration1.hashCode();
        int hash2 = duration2.hashCode();
        Assertions.assertTrue(hash1 == hash2, " generated hash1 : " + hash1 + " generated hash2 : " + hash2);
    }

    
    public Object[][] getDurationsForAdd() {
        return new Object[][] {
                // initVal, addVal, resultVal
                { "P1Y1M1DT1H1M1S", "P1Y1M1DT1H1M1S", "P2Y2M2DT2H2M2S" },
                { "P1Y1M1DT1H1M1S", "-P1Y1M1DT1H1M1S", "P0Y0M0DT0H0M0S" },
                { "-P1Y1M1DT1H1M1S", "-P1Y1M1DT1H1M1S", "-P2Y2M2DT2H2M2S" }, };
    }

    /*
     * Test for add(Duration rhs).
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getDurationsForAdd")
    public void checkDurationAdd(String initVal, String addVal, String result) {
        Duration durationInit = datatypeFactory.newDuration(initVal);
        Duration durationAdd = datatypeFactory.newDuration(addVal);
        Duration durationResult = datatypeFactory.newDuration(result);

        ValueAssertions.assertValueEquals(durationInit.add(durationAdd), durationResult);
    }

    
    public Object[][] getDurationsForAddNeg() {
        return new Object[][] {
                // initVal, addVal
                { "P1Y1M1DT1H1M1S", null },
                { "P1Y", "-P1D" },
                { "-P1Y", "P1D" }, };
    }

    /*
     * Test for add(Duration rhs) 'rhs' is null , should throw NPE. "1 year" +
     * "-1 day" or "-1 year" + "1 day" should throw IllegalStateException
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getDurationsForAddNeg")
    public void checkDurationAddNeg(String initVal, String addVal) {
        Throwable thrown = Assertions.assertThrows(Throwable.class, () -> {
            Duration durationInit = datatypeFactory.newDuration(initVal);
            Duration durationAdd = addVal == null ? null : datatypeFactory.newDuration(addVal);
    
            durationInit.add(durationAdd);
        });
        Assertions.assertTrue(NullPointerException.class.isInstance(thrown) || IllegalStateException.class.isInstance(thrown));
    }

    /*
     * Test Duration#compare(Duration duration) with large durations.
     *
     * Bug # 4972785 UnsupportedOperationException is expected
     *
     */
    @org.junit.jupiter.api.Test
    public void checkDurationCompareLarge() {
        Assertions.assertThrows(UnsupportedOperationException.class, () -> {
            String duration1Lex = "P100000000000000000000D";
            String duration2Lex = "PT2400000000000000000000H";
    
            Duration duration1 = datatypeFactory.newDuration(duration1Lex);
            Duration duration2 = datatypeFactory.newDuration(duration2Lex);
            duration1.compare(duration2);
    
        });
    }

    /*
     * Test Duration#getXMLSchemaType().
     *
     * Bug # 5049544 Duration.getXMLSchemaType shall return the correct result
     *
     */
    @org.junit.jupiter.api.Test
    public void checkDurationGetXMLSchemaType() {
        // DURATION
        Duration duration = datatypeFactory.newDuration("P1Y1M1DT1H1M1S");
        QName duration_xmlSchemaType = duration.getXMLSchemaType();
        ValueAssertions.assertValueEquals(duration_xmlSchemaType, DatatypeConstants.DURATION, "Expected DatatypeConstants.DURATION, returned " + duration_xmlSchemaType.toString());

        // DURATION_DAYTIME
        Duration duration_dayTime = datatypeFactory.newDuration("P1DT1H1M1S");
        QName duration_dayTime_xmlSchemaType = duration_dayTime.getXMLSchemaType();
        ValueAssertions.assertValueEquals(duration_dayTime_xmlSchemaType, DatatypeConstants.DURATION_DAYTIME, "Expected DatatypeConstants.DURATION_DAYTIME, returned "
                + duration_dayTime_xmlSchemaType.toString());

        // DURATION_YEARMONTH
        Duration duration_yearMonth = datatypeFactory.newDuration("P1Y1M");
        QName duration_yearMonth_xmlSchemaType = duration_yearMonth.getXMLSchemaType();
        ValueAssertions.assertValueEquals(duration_yearMonth_xmlSchemaType, DatatypeConstants.DURATION_YEARMONTH, "Expected DatatypeConstants.DURATION_YEARMONTH, returned "
                + duration_yearMonth_xmlSchemaType.toString());

    }


    private final int undef = DatatypeConstants.FIELD_UNDEFINED;
    private final BigInteger zero = BigInteger.ZERO;
    private final BigInteger one = BigInteger.ONE;

}
