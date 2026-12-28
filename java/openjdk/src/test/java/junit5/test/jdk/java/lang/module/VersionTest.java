/*
 * Copyright (c) 2015, 2021, Oracle and/or its affiliates. All rights reserved.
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
 * @run testng VersionTest
 * @summary Basic tests for java.lang.module.ModuleDescriptor.Version.
 */

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.lang.module.ModuleDescriptor.Version;




@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)

public class VersionTest {

    // valid version strings
    
    public Object[][] validVersions() {
        return new Object[][]{

            { "1.0",            null },
            { "1.0.0",          null },
            { "1.0.0.0",        null },

            { "99",             null },
            { "99.99",          null },
            { "99.99.99",       null },

            { "1-SNAPSHOT",     null },
            { "1.0-SNAPSHOT",   null },
            { "1.0.0-SNAPSHOT", null },

            { "9-ea",           null },
            { "9-ea+110",       null },
            { "9.3.2.1+42-8839942", null}

        };
    }

    // invalid version strings
    
    public Object[][] invalidVersions() {
        return new Object[][]{

            { null,            null },
            { "",              null },
            { "A1",            null },  // does not start with number
            { "1.0-",          null },  // empty branch

        };
    }

    // Test parsing valid version strings
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("validVersions")
    public void testParseValidVersions(String vs, String ignore) {
        Version v = Version.parse(vs);
        ValueAssertions.assertValueEquals(v.toString(), vs);
    }

    // Test parsing an invalid version strings
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("invalidVersions")
    public void testParseInvalidVersions(String vs, String ignore) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Version.parse(vs);
        });
    }

    // Test equals and hashCode
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("validVersions")
    public void testEqualsAndHashCode(String vs, String ignore) {

        Version v1 = Version.parse(vs);
        Version v2 = Version.parse(vs);
        ValueAssertions.assertValueEquals(v1, v2);
        ValueAssertions.assertValueEquals(v2, v1);
        ValueAssertions.assertValueEquals(v1.hashCode(), v2.hashCode());

        Version v3 = Version.parse("1.0-rhubarb");
        ValueAssertions.assertValueNotEquals(v1, v3);
        ValueAssertions.assertValueNotEquals(v2, v3);
        ValueAssertions.assertValueNotEquals(v3, v1);
        ValueAssertions.assertValueNotEquals(v3, v2);

    }

    // ordered version strings
    
    public Object[][] orderedVersions() {
        return new Object[][]{

            { "1.0",     "2.0" },
            { "1.0-SNAPSHOT", "1.0" },
            { "1.0-SNAPSHOT2", "1.0" },
            { "1.2.3-ea", "1.2.3" },
            { "1.2.3-ea+104", "1.2.3-ea+105" },
            { "1.2.3-ea+104-4084552", "1.2.3-ea+104-4084552+8849330" },
            { "1+104", "1+105" },
            { "1.0-alpha1", "1.0-alpha2" }

        };
    }

    /**
     * Test compareTo with ordered versions.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("orderedVersions")
    public void testCompareOrderedVersions(String vs1, String vs2) {

        Version v1 = Version.parse(vs1);
        Assertions.assertTrue(v1.compareTo(v1) == 0);

        Version v2 = Version.parse(vs2);
        Assertions.assertTrue(v2.compareTo(v2) == 0);

        // v1 < v2
        Assertions.assertTrue(v1.compareTo(v2) < 0);
        Assertions.assertTrue(v2.compareTo(v1) > 0);

    }

    // equal version strings
    
    public Object[][] equalVersions() {
        return new Object[][]{

            { "1",             "1.0.0" },
            { "1.0",           "1.0.0" },
            { "1.0-beta",      "1.0.0-beta" },
            { "1.0-1.1",       "1.0-1..1" },
            { "1.0-1+1",       "1.0-1.+1" },
            { "1.0-1+1.1",     "1.0-1+1..1" },

        };
    }

    /**
     * Test compareTo with equal versions.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("equalVersions")
    public void testCompareEqualsVersions(String vs1, String vs2) {

        Version v1 = Version.parse(vs1);
        Assertions.assertTrue(v1.compareTo(v1) == 0);

        Version v2 = Version.parse(vs2);
        Assertions.assertTrue(v2.compareTo(v2) == 0);

        Assertions.assertTrue(v1.compareTo(v2) == 0);
        Assertions.assertTrue(v2.compareTo(v1) == 0);
        ValueAssertions.assertValueEquals(v1, v2);
        ValueAssertions.assertValueEquals(v2, v1);

    }

}
