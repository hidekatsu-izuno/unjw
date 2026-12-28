/*
 * Copyright (c) 2012, 2024, Oracle and/or its affiliates. All rights reserved.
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
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.DataOutputStream;
import java.io.ObjectInputStream;
import java.io.ObjectStreamConstants;
import java.lang.reflect.Field;
import java.time.DateTimeException;
import java.time.Instant;
import java.time.LocalTime;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.time.format.TextStyle;
import java.time.temporal.TemporalAccessor;
import java.time.temporal.TemporalField;
import java.time.temporal.TemporalQueries;
import java.time.temporal.TemporalQuery;
import java.time.zone.ZoneRulesException;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import java.util.Set;




/**
 * Test ZoneId.
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)

public class TCKZoneId extends AbstractTCKTest {

    //-----------------------------------------------------------------------
    // SHORT_IDS
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_constant_OLD_IDS_POST_2024b() {
        Map<String, String> ids = ZoneId.SHORT_IDS;
        ValueAssertions.assertValueEquals(ids.get("EST"), "America/Panama");
        ValueAssertions.assertValueEquals(ids.get("MST"), "America/Phoenix");
        ValueAssertions.assertValueEquals(ids.get("HST"), "Pacific/Honolulu");
        ValueAssertions.assertValueEquals(ids.get("ACT"), "Australia/Darwin");
        ValueAssertions.assertValueEquals(ids.get("AET"), "Australia/Sydney");
        ValueAssertions.assertValueEquals(ids.get("AGT"), "America/Argentina/Buenos_Aires");
        ValueAssertions.assertValueEquals(ids.get("ART"), "Africa/Cairo");
        ValueAssertions.assertValueEquals(ids.get("AST"), "America/Anchorage");
        ValueAssertions.assertValueEquals(ids.get("BET"), "America/Sao_Paulo");
        ValueAssertions.assertValueEquals(ids.get("BST"), "Asia/Dhaka");
        ValueAssertions.assertValueEquals(ids.get("CAT"), "Africa/Harare");
        ValueAssertions.assertValueEquals(ids.get("CNT"), "America/St_Johns");
        ValueAssertions.assertValueEquals(ids.get("CST"), "America/Chicago");
        ValueAssertions.assertValueEquals(ids.get("CTT"), "Asia/Shanghai");
        ValueAssertions.assertValueEquals(ids.get("EAT"), "Africa/Addis_Ababa");
        ValueAssertions.assertValueEquals(ids.get("ECT"), "Europe/Paris");
        ValueAssertions.assertValueEquals(ids.get("IET"), "America/Indiana/Indianapolis");
        ValueAssertions.assertValueEquals(ids.get("IST"), "Asia/Kolkata");
        ValueAssertions.assertValueEquals(ids.get("JST"), "Asia/Tokyo");
        ValueAssertions.assertValueEquals(ids.get("MIT"), "Pacific/Apia");
        ValueAssertions.assertValueEquals(ids.get("NET"), "Asia/Yerevan");
        ValueAssertions.assertValueEquals(ids.get("NST"), "Pacific/Auckland");
        ValueAssertions.assertValueEquals(ids.get("PLT"), "Asia/Karachi");
        ValueAssertions.assertValueEquals(ids.get("PNT"), "America/Phoenix");
        ValueAssertions.assertValueEquals(ids.get("PRT"), "America/Puerto_Rico");
        ValueAssertions.assertValueEquals(ids.get("PST"), "America/Los_Angeles");
        ValueAssertions.assertValueEquals(ids.get("SST"), "Pacific/Guadalcanal");
        ValueAssertions.assertValueEquals(ids.get("VST"), "Asia/Ho_Chi_Minh");
    }

    @org.junit.jupiter.api.Test
    public void test_constant_OLD_IDS_POST_2024b_immutable() {
        Assertions.assertThrows(UnsupportedOperationException.class, () -> {
            Map<String, String> ids = ZoneId.SHORT_IDS;
            ids.clear();
        });
    }

    //-----------------------------------------------------------------------
    // getAvailableZoneIds()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_getAvailableGroupIds() {
        Set<String> zoneIds = ZoneId.getAvailableZoneIds();
        ValueAssertions.assertValueEquals(zoneIds.contains("Europe/London"), true);
        zoneIds.clear();
        ValueAssertions.assertValueEquals(zoneIds.size(), 0);
        Set<String> zoneIds2 = ZoneId.getAvailableZoneIds();
        ValueAssertions.assertValueEquals(zoneIds2.contains("Europe/London"), true);
    }

    //-----------------------------------------------------------------------
    // mapped factory
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_of_string_Map() {
        Map<String, String> map = new HashMap<>();
        map.put("LONDON", "Europe/London");
        map.put("PARIS", "Europe/Paris");
        ZoneId test = ZoneId.of("LONDON", map);
        ValueAssertions.assertValueEquals(test.getId(), "Europe/London");
    }

    @org.junit.jupiter.api.Test
    public void test_of_string_Map_lookThrough() {
        Map<String, String> map = new HashMap<>();
        map.put("LONDON", "Europe/London");
        map.put("PARIS", "Europe/Paris");
        ZoneId test = ZoneId.of("Europe/Madrid", map);
        ValueAssertions.assertValueEquals(test.getId(), "Europe/Madrid");
    }

    @org.junit.jupiter.api.Test
    public void test_of_string_Map_emptyMap() {
        Map<String, String> map = new HashMap<>();
        ZoneId test = ZoneId.of("Europe/Madrid", map);
        ValueAssertions.assertValueEquals(test.getId(), "Europe/Madrid");
    }

    @org.junit.jupiter.api.Test
    public void test_of_string_Map_badFormat() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            Map<String, String> map = new HashMap<>();
            ZoneId.of("Not known", map);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_of_string_Map_unknown() {
        Assertions.assertThrows(ZoneRulesException.class, () -> {
            Map<String, String> map = new HashMap<>();
            ZoneId.of("Unknown", map);
        });
    }

    //-----------------------------------------------------------------------
    // regular factory and .normalized()
    //-----------------------------------------------------------------------
    
    Object[][] data_offsetBasedValid() {
        return new Object[][] {
                {"Z", "Z"},
                {"+0", "Z"},
                {"-0", "Z"},
                {"+00", "Z"},
                {"+0000", "Z"},
                {"+00:00", "Z"},
                {"+000000", "Z"},
                {"+00:00:00", "Z"},
                {"-00", "Z"},
                {"-0000", "Z"},
                {"-00:00", "Z"},
                {"-000000", "Z"},
                {"-00:00:00", "Z"},
                {"+5", "+05:00"},
                {"+01", "+01:00"},
                {"+0100", "+01:00"},
                {"+01:00", "+01:00"},
                {"+010000", "+01:00"},
                {"+01:00:00", "+01:00"},
                {"+12", "+12:00"},
                {"+1234", "+12:34"},
                {"+12:34", "+12:34"},
                {"+123456", "+12:34:56"},
                {"+12:34:56", "+12:34:56"},
                {"-02", "-02:00"},
                {"-5", "-05:00"},
                {"-0200", "-02:00"},
                {"-02:00", "-02:00"},
                {"-020000", "-02:00"},
                {"-02:00:00", "-02:00"},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_offsetBasedValid")
    public void factory_of_String_offsetBasedValid_noPrefix(String input, String id) {
        ZoneId test = ZoneId.of(input);
        ValueAssertions.assertValueEquals(test.getId(), id);
        ValueAssertions.assertValueEquals(test, ZoneOffset.of(id));
        ValueAssertions.assertValueEquals(test.normalized(), ZoneOffset.of(id));
        ValueAssertions.assertValueEquals(test.getDisplayName(TextStyle.FULL, Locale.UK), id);
        ValueAssertions.assertValueEquals(test.getRules().isFixedOffset(), true);
        ValueAssertions.assertValueEquals(test.getRules().getOffset(Instant.EPOCH), ZoneOffset.of(id));
    }

    //-----------------------------------------------------------------------
    
    Object[][] data_offsetBasedValidPrefix() {
        return new Object[][] {
                {"", "", "Z"},
                {"+0", "", "Z"},
                {"-0", "", "Z"},
                {"+00", "", "Z"},
                {"+0000", "", "Z"},
                {"+00:00", "", "Z"},
                {"+000000", "", "Z"},
                {"+00:00:00", "", "Z"},
                {"-00", "", "Z"},
                {"-0000", "", "Z"},
                {"-00:00", "", "Z"},
                {"-000000", "", "Z"},
                {"-00:00:00", "", "Z"},
                {"+5", "+05:00", "+05:00"},
                {"+01", "+01:00", "+01:00"},
                {"+0100", "+01:00", "+01:00"},
                {"+01:00", "+01:00", "+01:00"},
                {"+010000", "+01:00", "+01:00"},
                {"+01:00:00", "+01:00", "+01:00"},
                {"+12", "+12:00", "+12:00"},
                {"+1234", "+12:34", "+12:34"},
                {"+12:34", "+12:34", "+12:34"},
                {"+123456", "+12:34:56", "+12:34:56"},
                {"+12:34:56", "+12:34:56", "+12:34:56"},
                {"-02", "-02:00", "-02:00"},
                {"-5", "-05:00", "-05:00"},
                {"-0200", "-02:00", "-02:00"},
                {"-02:00", "-02:00", "-02:00"},
                {"-020000", "-02:00", "-02:00"},
                {"-02:00:00", "-02:00", "-02:00"},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_offsetBasedValidPrefix")
    public void factory_of_String_offsetBasedValid_prefixUTC(String input, String id, String offsetId) {
        ZoneId test = ZoneId.of("UTC" + input);
        ValueAssertions.assertValueEquals(test.getId(), "UTC" + id);
        ValueAssertions.assertValueEquals(test.getRules(), ZoneOffset.of(offsetId).getRules());
        ValueAssertions.assertValueEquals(test.normalized(), ZoneOffset.of(offsetId));
        ValueAssertions.assertValueEquals(test.getDisplayName(TextStyle.FULL, Locale.UK), displayName("UTC" + id));
        ValueAssertions.assertValueEquals(test.getRules().isFixedOffset(), true);
        ValueAssertions.assertValueEquals(test.getRules().getOffset(Instant.EPOCH), ZoneOffset.of(offsetId));
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_offsetBasedValidPrefix")
    public void factory_of_String_offsetBasedValid_prefixGMT(String input, String id, String offsetId) {
        ZoneId test = ZoneId.of("GMT" + input);
        ValueAssertions.assertValueEquals(test.getId(), "GMT" + id);
        ValueAssertions.assertValueEquals(test.getRules(), ZoneOffset.of(offsetId).getRules());
        ValueAssertions.assertValueEquals(test.normalized(), ZoneOffset.of(offsetId));
        ValueAssertions.assertValueEquals(test.getDisplayName(TextStyle.FULL, Locale.UK), displayName("GMT" + id));
        ValueAssertions.assertValueEquals(test.getRules().isFixedOffset(), true);
        ValueAssertions.assertValueEquals(test.getRules().getOffset(Instant.EPOCH), ZoneOffset.of(offsetId));
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_offsetBasedValidPrefix")
    public void factory_of_String_offsetBasedValid_prefixUT(String input, String id, String offsetId) {
        ZoneId test = ZoneId.of("UT" + input);
        ValueAssertions.assertValueEquals(test.getId(), "UT" + id);
        ValueAssertions.assertValueEquals(test.getRules(), ZoneOffset.of(offsetId).getRules());
        ValueAssertions.assertValueEquals(test.normalized(), ZoneOffset.of(offsetId));
        ValueAssertions.assertValueEquals(test.getDisplayName(TextStyle.FULL, Locale.UK), displayName("UT" + id));
        ValueAssertions.assertValueEquals(test.getRules().isFixedOffset(), true);
        ValueAssertions.assertValueEquals(test.getRules().getOffset(Instant.EPOCH), ZoneOffset.of(offsetId));
    }

    private String displayName(String id) {
        if (id.equals("GMT")) {
            return "Greenwich Mean Time";
        }
        if (id.equals("GMT0")) {
            return "Greenwich Mean Time";
        }
        if (id.equals("UTC")) {
            return "Coordinated Universal Time";
        }
        return id;
    }

    //-----------------------------------------------------------------------
    
    Object[][] data_prefixValid() {
        return new Object[][] {
                {"GMT", "+01:00"},
                {"UTC", "+01:00"},
                {"UT", "+01:00"},
                {"", "+01:00"},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_prefixValid")
    public void test_prefixOfOffset(String prefix, String offset) {
        ZoneOffset zoff = ZoneOffset.of(offset);
        ZoneId zoneId = ZoneId.ofOffset(prefix, zoff);
        ValueAssertions.assertValueEquals(zoneId.getId(), prefix + zoff.getId(), "in correct id for : " + prefix + ", zoff: " + zoff);

    }

    //-----------------------------------------------------------------------
    
    Object[][] data_prefixInvalid() {
        return new Object[][] {
                {"GM", "+01:00"},
                {"U", "+01:00"},
                {"UTC0", "+01:00"},
                {"A", "+01:00"},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_prefixInvalid")
    public void test_invalidPrefixOfOffset(String prefix, String offset) {
        Assertions.assertThrows(java.lang.IllegalArgumentException.class, () -> {
            ZoneOffset zoff = ZoneOffset.of(offset);
            ZoneId zoneId = ZoneId.ofOffset(prefix, zoff);
            Assertions.fail("should have thrown an exception for prefix: " + prefix);
        });
    }

    @org.junit.jupiter.api.Test
    public void test_nullPrefixOfOffset() {
        Assertions.assertThrows(java.lang.NullPointerException.class, () -> {
            ZoneId.ofOffset(null, ZoneOffset.ofTotalSeconds(1));
        });
    }

    @org.junit.jupiter.api.Test
    public void test_nullOffsetOfOffset() {
        Assertions.assertThrows(java.lang.NullPointerException.class, () -> {
            ZoneId.ofOffset("GMT", null);
        });
    }

    //-----------------------------------------------------------------------
    
    Object[][] data_offsetBasedValidOther() {
        return new Object[][] {
                {"GMT", "Z"},
                {"GMT0", "Z"},
                {"UCT", "Z"},
                {"Greenwich", "Z"},
                {"Universal", "Z"},
                {"Zulu", "Z"},
                {"Etc/GMT", "Z"},
                {"Etc/GMT+0", "Z"},
                {"Etc/GMT+1", "-01:00"},
                {"Etc/GMT-1", "+01:00"},
                {"Etc/GMT+9", "-09:00"},
                {"Etc/GMT-9", "+09:00"},
                {"Etc/GMT0", "Z"},
                {"Etc/UCT", "Z"},
                {"Etc/UTC", "Z"},
                {"Etc/Greenwich", "Z"},
                {"Etc/Universal", "Z"},
                {"Etc/Zulu", "Z"},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_offsetBasedValidOther")
    public void factory_of_String_offsetBasedValidOther(String input, String offsetId) {
        ZoneId test = ZoneId.of(input);
        ValueAssertions.assertValueEquals(test.getId(), input);
        ValueAssertions.assertValueEquals(test.getRules(), ZoneOffset.of(offsetId).getRules());
        ValueAssertions.assertValueEquals(test.normalized(), ZoneOffset.of(offsetId));
    }

    //-----------------------------------------------------------------------
    
    Object[][] data_offsetBasedInvalid() {
        return new Object[][] {
                {"A"}, {"B"}, {"C"}, {"D"}, {"E"}, {"F"}, {"G"}, {"H"}, {"I"}, {"J"}, {"K"}, {"L"}, {"M"},
                {"N"}, {"O"}, {"P"}, {"Q"}, {"R"}, {"S"}, {"T"}, {"U"}, {"V"}, {"W"}, {"X"}, {"Y"}, {"Z"},
                {"+0:00"}, {"+00:0"}, {"+0:0"},
                {"+000"}, {"+00000"},
                {"+0:00:00"}, {"+00:0:00"}, {"+00:00:0"}, {"+0:0:0"}, {"+0:0:00"}, {"+00:0:0"}, {"+0:00:0"},
                {"+01_00"}, {"+01;00"}, {"+01@00"}, {"+01:AA"},
                {"+19"}, {"+19:00"}, {"+18:01"}, {"+18:00:01"}, {"+1801"}, {"+180001"},
                {"-0:00"}, {"-00:0"}, {"-0:0"},
                {"-000"}, {"-00000"},
                {"-0:00:00"}, {"-00:0:00"}, {"-00:00:0"}, {"-0:0:0"}, {"-0:0:00"}, {"-00:0:0"}, {"-0:00:0"},
                {"-19"}, {"-19:00"}, {"-18:01"}, {"-18:00:01"}, {"-1801"}, {"-180001"},
                {"-01_00"}, {"-01;00"}, {"-01@00"}, {"-01:AA"},
                {"@01:00"},
                {"0"},
                {"UT0"},
                {"UTZ"},
                {"UTC0"},
                {"UTCZ"},
                {"GMTZ"},  // GMT0 is valid in ZoneRulesProvider
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_offsetBasedInvalid")
    public void factory_of_String_offsetBasedInvalid_noPrefix(String id) {
        Assertions.assertThrows(DateTimeException.class, () -> {
            if (id.equals("Z")) {
                throw new DateTimeException("Fake exception: Z alone is valid, not invalid");
            }
            ZoneId.of(id);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_offsetBasedInvalid")
    public void factory_of_String_offsetBasedInvalid_prefixUTC(String id) {
        Assertions.assertThrows(DateTimeException.class, () -> {
            ZoneId.of("UTC" + id);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_offsetBasedInvalid")
    public void factory_of_String_offsetBasedInvalid_prefixGMT(String id) {
        Assertions.assertThrows(DateTimeException.class, () -> {
            if (id.equals("0")) {
                throw new DateTimeException("Fake exception: GMT0 is valid, not invalid");
            }
            ZoneId.of("GMT" + id);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_offsetBasedInvalid")
    public void factory_of_String_offsetBasedInvalid_prefixUT(String id) {
        Assertions.assertThrows(DateTimeException.class, () -> {
            if (id.equals("C")) {
                throw new DateTimeException("Fake exception: UT + C = UTC, thus it is valid, not invalid");
            }
            ZoneId.of("UT" + id);
        });
    }

    //-----------------------------------------------------------------------
    
    Object[][] data_regionBasedInvalid() {
        // \u00ef is a random unicode character
        return new Object[][] {
                {""}, {":"}, {"#"},
                {"\u00ef"}, {"`"}, {"!"}, {"\""}, {"\u00ef"}, {"$"}, {"^"}, {"&"}, {"*"}, {"("}, {")"}, {"="},
                {"\\"}, {"|"}, {","}, {"<"}, {">"}, {"?"}, {";"}, {"'"}, {"["}, {"]"}, {"{"}, {"}"},
                {"\u00ef:A"}, {"`:A"}, {"!:A"}, {"\":A"}, {"\u00ef:A"}, {"$:A"}, {"^:A"}, {"&:A"}, {"*:A"}, {"(:A"}, {"):A"}, {"=:A"}, {"+:A"},
                {"\\:A"}, {"|:A"}, {",:A"}, {"<:A"}, {">:A"}, {"?:A"}, {";:A"}, {"::A"}, {"':A"}, {"@:A"}, {"~:A"}, {"[:A"}, {"]:A"}, {"{:A"}, {"}:A"},
                {"A:B#\u00ef"}, {"A:B#`"}, {"A:B#!"}, {"A:B#\""}, {"A:B#\u00ef"}, {"A:B#$"}, {"A:B#^"}, {"A:B#&"}, {"A:B#*"},
                {"A:B#("}, {"A:B#)"}, {"A:B#="}, {"A:B#+"},
                {"A:B#\\"}, {"A:B#|"}, {"A:B#,"}, {"A:B#<"}, {"A:B#>"}, {"A:B#?"}, {"A:B#;"}, {"A:B#:"},
                {"A:B#'"}, {"A:B#@"}, {"A:B#~"}, {"A:B#["}, {"A:B#]"}, {"A:B#{"}, {"A:B#}"},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_regionBasedInvalid")
    public void factory_of_String_regionBasedInvalid(String id) {
        Assertions.assertThrows(DateTimeException.class, () -> {
            ZoneId.of(id);
        });
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_of_String_region_EuropeLondon() {
        ZoneId test = ZoneId.of("Europe/London");
        ValueAssertions.assertValueEquals(test.getId(), "Europe/London");
        ValueAssertions.assertValueEquals(test.getRules().isFixedOffset(), false);
        ValueAssertions.assertValueEquals(test.normalized(), test);
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_of_String_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ZoneId.of(null);
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_of_String_badFormat() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            ZoneId.of("Unknown rule");
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_of_String_unknown() {
        Assertions.assertThrows(ZoneRulesException.class, () -> {
            ZoneId.of("Unknown");
        });
    }

    //-----------------------------------------------------------------------
    // from(TemporalAccessor)
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void factory_from_TemporalAccessor_zoneId() {
        TemporalAccessor mock = new TemporalAccessor() {
            @Override
            public boolean isSupported(TemporalField field) {
                return false;
            }
            @Override
            public long getLong(TemporalField field) {
                throw new DateTimeException("Mock");
            }
            @SuppressWarnings("unchecked")
            @Override
            public <R> R query(TemporalQuery<R> query) {
                if (query == TemporalQueries.zoneId()) {
                    return (R) ZoneId.of("Europe/Paris");
                }
                return TemporalAccessor.super.query(query);
            }
        };
        ValueAssertions.assertValueEquals(ZoneId.from(mock),  ZoneId.of("Europe/Paris"));
    }

    @org.junit.jupiter.api.Test
    public void factory_from_TemporalAccessor_offset() {
        ZoneOffset offset = ZoneOffset.ofHours(1);
        ValueAssertions.assertValueEquals(ZoneId.from(offset), offset);
    }

    @org.junit.jupiter.api.Test
    public void factory_from_TemporalAccessor_invalid_noDerive() {
        Assertions.assertThrows(DateTimeException.class, () -> {
            ZoneId.from(LocalTime.of(12, 30));
        });
    }

    @org.junit.jupiter.api.Test
    public void factory_from_TemporalAccessor_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ZoneId.from(null);
        });
    }

    //-----------------------------------------------------------------------
    // equals() / hashCode()
    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_equals() {
        ZoneId test1 = ZoneId.of("Europe/London");
        ZoneId test2 = ZoneId.of("Europe/Paris");
        ZoneId test2b = ZoneId.of("Europe/Paris");
        ValueAssertions.assertValueEquals(test1.equals(test2), false);
        ValueAssertions.assertValueEquals(test2.equals(test1), false);

        ValueAssertions.assertValueEquals(test1.equals(test1), true);
        ValueAssertions.assertValueEquals(test2.equals(test2), true);
        ValueAssertions.assertValueEquals(test2.equals(test2b), true);

        ValueAssertions.assertValueEquals(test1.hashCode() == test1.hashCode(), true);
        ValueAssertions.assertValueEquals(test2.hashCode() == test2.hashCode(), true);
        ValueAssertions.assertValueEquals(test2.hashCode() == test2b.hashCode(), true);
    }

    @org.junit.jupiter.api.Test
    public void test_equals_null() {
        ValueAssertions.assertValueEquals(ZoneId.of("Europe/London").equals(null), false);
    }

    @org.junit.jupiter.api.Test
    public void test_equals_notEqualWrongType() {
        ValueAssertions.assertValueEquals(ZoneId.of("Europe/London").equals("Europe/London"), false);
    }

    //-----------------------------------------------------------------------
    // toString()
    //-----------------------------------------------------------------------
    
    Object[][] data_toString() {
        return new Object[][] {
                {"Europe/London", "Europe/London"},
                {"Europe/Paris", "Europe/Paris"},
                {"Europe/Berlin", "Europe/Berlin"},
                {"Z", "Z"},
                {"+01:00", "+01:00"},
                {"UTC", "UTC"},
                {"UTC+01:00", "UTC+01:00"},
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("data_toString")
    public void test_toString(String id, String expected) {
        ZoneId test = ZoneId.of(id);
        ValueAssertions.assertValueEquals(test.toString(), expected);
    }

}
