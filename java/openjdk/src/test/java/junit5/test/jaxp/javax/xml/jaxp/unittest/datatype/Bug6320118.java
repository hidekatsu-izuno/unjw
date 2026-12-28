/*
 * Copyright (c) 2014, 2024, Oracle and/or its affiliates. All rights reserved.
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

package datatype;

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import javax.xml.datatype.DatatypeConfigurationException;
import javax.xml.datatype.DatatypeFactory;
import javax.xml.datatype.XMLGregorianCalendar;




/*
 * @test
 * @bug 6320118
 * @library /javax/xml/jaxp/libs /javax/xml/jaxp/unittest
 * @run testng/othervm datatype.Bug6320118
 * @summary Test xml datatype XMLGregorianCalendar.
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class Bug6320118 {

    DatatypeFactory df;

    @org.junit.jupiter.api.BeforeAll
    public void createDataTypeFactory() throws DatatypeConfigurationException {
        df = DatatypeFactory.newInstance();
    }

    @org.junit.jupiter.api.Test
    public void test1() {
        XMLGregorianCalendar calendar = df.newXMLGregorianCalendar(1970, 1, 1, 24, 0, 0, 0, 0);
        ValueAssertions.assertValueEquals(calendar.getYear(), 1970);
        ValueAssertions.assertValueEquals(calendar.getMonth(), 1);
        ValueAssertions.assertValueEquals(calendar.getDay(), 2);
        ValueAssertions.assertValueEquals(calendar.getHour(), 0, "hour 24 needs to be treated as hour 0 of next day");
    }

    @org.junit.jupiter.api.Test
    public void test2() {
        XMLGregorianCalendar calendar = df.newXMLGregorianCalendarTime(24, 0, 0, 0);
        ValueAssertions.assertValueEquals(calendar.getHour(), 0, "hour 24 needs to be treated as hour 0 of next day");
    }

    @org.junit.jupiter.api.Test
    public void test3() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            XMLGregorianCalendar calendar = df.newXMLGregorianCalendar();
            // Must fail as other params are not 0 but undefined
            calendar.setHour(24);
        });
    }

    @org.junit.jupiter.api.Test
    public void test4() {
        XMLGregorianCalendar calendar = df.newXMLGregorianCalendar();
        calendar.setTime(24, 0, 0, 0);
        ValueAssertions.assertValueEquals(calendar.getHour(), 0, "hour 24 needs to be treated as hour 0 of next day");
    }

}
