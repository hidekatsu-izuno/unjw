/*
 * Copyright (c) 2014, Oracle and/or its affiliates. All rights reserved.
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
package test.sql;

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.io.BufferedReader;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.CharArrayReader;
import java.io.CharArrayWriter;
import java.io.File;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.io.PrintWriter;
import java.sql.Driver;
import java.sql.DriverManager;
import java.sql.SQLException;
import java.util.Collection;
import java.util.Collections;
import java.util.Properties;
import java.util.stream.Collectors;






import util.StubDriver;

@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class DriverManagerTests {

    private final String StubDriverURL = "jdbc:tennis:boy";
    private final String StubDriverDAURL = "jdbc:luckydog:tennis";
    private final String InvalidURL = "jdbc:cardio:tennis";
    private String[] results = {"output", "more output", "and more", "the end"};
    private String noOutput = "should not find this";

    public DriverManagerTests() {
    }

    @org.junit.jupiter.api.BeforeAll
    public static void setUpClass() throws Exception {
    }

    @org.junit.jupiter.api.AfterAll
    public static void tearDownClass() throws Exception {
    }

    @org.junit.jupiter.api.BeforeEach
    public void setUpMethod() throws Exception {
        removeAllDrivers();
    }

    @org.junit.jupiter.api.AfterEach
    public void tearDownMethod() throws Exception {
    }

    /**
     * Utility method to remove all registered drivers
     */
    private static void removeAllDrivers() {
        java.util.Enumeration e = DriverManager.getDrivers();
        while (e.hasMoreElements()) {
            try {
                DriverManager.deregisterDriver((Driver) (e.nextElement()));
            } catch (SQLException ex) {
                System.out.print(ex.getMessage());
            }
        }
    }

    /**
     * Utility method to see if a driver is registered
     */
    private boolean isDriverRegistered(Driver d) {
        boolean foundDriver = false;
        java.util.Enumeration e = DriverManager.getDrivers();
        while (e.hasMoreElements()) {
            if (d == (Driver) e.nextElement()) {
                foundDriver = true;
                break;
            }
        }
        return foundDriver;
    }

    /**
     * Validate that values set using setLoginTimeout will be returned by
     * getLoginTimeout
     */
    @org.junit.jupiter.api.Test
    public void test() {
        int[] vals = {-1, 0, 5};
        for (int val : vals) {
            DriverManager.setLoginTimeout(val);
            ValueAssertions.assertValueEquals(val, DriverManager.getLoginTimeout());
        }
    }

    /**
     * Validate that NullPointerException is thrown when null is passed to
     * registerDriver
     */
    @org.junit.jupiter.api.Test
    public void test1() throws Exception {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Driver d = null;
            DriverManager.registerDriver(d);
        });
    }

    /**
     * Validate that NullPointerException is thrown when null is passed to
     * registerDriver
     */
    @org.junit.jupiter.api.Test
    public void test2() throws Exception {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Driver d = null;
            DriverManager.registerDriver(d, null);
        });
    }

    /**
     * Validate that a null value allows for deRegisterDriver to return
     */
    @org.junit.jupiter.api.Test
    public void test3() throws Exception {
        DriverManager.deregisterDriver(null);

    }

    /**
     * Validate that SQLException is thrown when there is no Driver to service
     * the URL
     */
    @org.junit.jupiter.api.Test
    public void test4() throws Exception {
        Assertions.assertThrows(SQLException.class, () -> {
            DriverManager.getConnection(InvalidURL);
        });
    }

    /**
     * Validate that SQLException is thrown when there is no Driver to service
     * the URL
     */
    @org.junit.jupiter.api.Test
    public void test5() throws Exception {
        Assertions.assertThrows(SQLException.class, () -> {
            DriverManager.getConnection(InvalidURL, new Properties());
        });
    }

    /**
     * Validate that SQLException is thrown when there is no Driver to service
     * the URL
     */
    @org.junit.jupiter.api.Test
    public void test6() throws Exception {
        Assertions.assertThrows(SQLException.class, () -> {
            DriverManager.getConnection(InvalidURL, "LuckyDog", "tennisanyone");
        });
    }

    /**
     * Validate that SQLException is thrown when null is passed for the URL
     */
    @org.junit.jupiter.api.Test
    public void test7() throws Exception {
        Assertions.assertThrows(SQLException.class, () -> {
            DriverManager.getConnection(null);
        });
    }

    /**
     * Validate that SQLException is thrown when null is passed for the URL
     */
    @org.junit.jupiter.api.Test
    public void test8() throws Exception {
        Assertions.assertThrows(SQLException.class, () -> {
            DriverManager.getConnection(null, new Properties());
        });
    }

    /**
     * Validate that SQLException is thrown when null is passed for the URL
     */
    @org.junit.jupiter.api.Test
    public void test9() throws Exception {
        Assertions.assertThrows(SQLException.class, () -> {
            DriverManager.getConnection(null, "LuckyDog", "tennisanyone");
        });
    }

    /**
     * Validate that SQLException is thrown when there is no Driver to service
     * the URL
     */
    @org.junit.jupiter.api.Test
    public void test10() throws Exception {
        Assertions.assertThrows(SQLException.class, () -> {
            DriverManager.getDriver(InvalidURL);
        });
    }

    /**
     * Validate that SQLException is thrown when null is passed for the URL
     */
    @org.junit.jupiter.api.Test
    public void test11() throws Exception {
        Assertions.assertThrows(SQLException.class, () -> {
            DriverManager.getDriver(null);
        });
    }

    /**
     * Validate that a non-null Driver is returned by getDriver when a valid URL
     * is specified
     */
    @org.junit.jupiter.api.Test
    public void test12() throws Exception {

        DriverManager.registerDriver(new StubDriver());
        Assertions.assertTrue(DriverManager.getDriver(StubDriverURL) != null);
    }

    /**
     * Validate that SQLException is thrown when the URL is not valid for any of
     * the registered drivers
     */
    @org.junit.jupiter.api.Test
    public void test13() throws Exception {
        Assertions.assertThrows(SQLException.class, () -> {
            DriverManager.registerDriver(new StubDriver());
            DriverManager.getDriver(InvalidURL);
        });
    }

    /**
     * Validate that a Connection object is returned when a valid URL is
     * specified to getConnection
     *
     */
    @org.junit.jupiter.api.Test
    public void test14() throws Exception {

        DriverManager.registerDriver(new StubDriver());
        Assertions.assertTrue(
                DriverManager.getConnection(StubDriverURL) != null);
        Assertions.assertTrue(DriverManager.getConnection(StubDriverURL,
                "LuckyDog", "tennisanyone") != null);
        Properties props = new Properties();
        props.put("user", "LuckyDog");
        props.put("password", "tennisanyone");
        Assertions.assertTrue(
                DriverManager.getConnection(StubDriverURL,
                        props) != null);
    }

    /**
     * Register a driver and make sure you find it via its URL. Deregister the
     * driver and validate it is not longer registered
     *
     * @throws Exception
     */
    @org.junit.jupiter.api.Test
    public void test15() throws Exception {
        DriverManager.registerDriver(new StubDriver());
        Driver d = DriverManager.getDriver(StubDriverURL);
        Assertions.assertTrue(d != null);
        Assertions.assertTrue(isDriverRegistered(d));
        DriverManager.deregisterDriver(d);
        Assertions.assertFalse(isDriverRegistered(d));
    }

    /**
     * Validate that DriverAction.release is called when a driver is registered
     * via registerDriver(Driver, DriverAction)
     *
     * @throws Exception
     */
    @org.junit.jupiter.api.Test
    public void test16() throws Exception {
        File file = new File(util.StubDriverDA.DriverActionCalled);
        file.delete();
        Assertions.assertFalse(file.exists());
        Driver d = null;
        Class.forName("util.StubDriverDA");
        d = DriverManager.getDriver(StubDriverDAURL);
        DriverManager.deregisterDriver(d);
        Assertions.assertFalse(isDriverRegistered(d), "Driver is registered");
        Assertions.assertTrue(file.exists());
    }

    /**
     * Create a PrintStream and use to send output via DriverManager.println
     * Validate that if you disable the stream, the output sent is not present
     */
    @org.junit.jupiter.api.Test
    public void tests17() throws Exception {
        ByteArrayOutputStream os = new ByteArrayOutputStream();
        PrintStream ps = new PrintStream(os);
        DriverManager.setLogStream(ps);
        Assertions.assertTrue(DriverManager.getLogStream() == ps);

        DriverManager.println(results[0]);
        DriverManager.setLogStream((PrintStream) null);
        Assertions.assertTrue(DriverManager.getLogStream() == null);
        DriverManager.println(noOutput);
        DriverManager.setLogStream(ps);
        DriverManager.println(results[1]);
        DriverManager.println(results[2]);
        DriverManager.println(results[3]);
        DriverManager.setLogStream((PrintStream) null);
        DriverManager.println(noOutput);

        /*
         * Check we do not get the output when the stream is disabled
         */
        InputStreamReader is
                = new InputStreamReader(new ByteArrayInputStream(os.toByteArray()));
        BufferedReader reader = new BufferedReader(is);
        for (String result : results) {
            Assertions.assertTrue(result.equals(reader.readLine()));
        }
    }

    /**
     * Create a PrintWriter and use it to send output via DriverManager.println
     * Validate that if you disable the writer, the output sent is not present
     */
    @org.junit.jupiter.api.Test
    public void tests18() throws Exception {
        CharArrayWriter cw = new CharArrayWriter();
        PrintWriter pw = new PrintWriter(cw);
        DriverManager.setLogWriter(pw);
        Assertions.assertTrue(DriverManager.getLogWriter() == pw);

        DriverManager.println(results[0]);
        DriverManager.setLogWriter(null);
        Assertions.assertTrue(DriverManager.getLogWriter() == null);
        DriverManager.println(noOutput);
        DriverManager.setLogWriter(pw);
        DriverManager.println(results[1]);
        DriverManager.println(results[2]);
        DriverManager.println(results[3]);
        DriverManager.setLogWriter(null);
        DriverManager.println(noOutput);

        /*
         * Check we do not get the output when the stream is disabled
         */
        BufferedReader reader
                = new BufferedReader(new CharArrayReader(cw.toCharArray()));
        for (String result : results) {
            Assertions.assertTrue(result.equals(reader.readLine()));
        }
    }

    /**
     * Register some driver implementations and validate that the driver
     * elements covered by the Enumeration obtained from
     * {@link DriverManager#getDrivers()} are the same as driver elements
     * covered by the stream obtained from {@link DriverManager#drivers()}}
     */
    @org.junit.jupiter.api.Test
    public void tests19() throws Exception {
        int n = 8;
        for (int i = 0; i < n; i++) {
            DriverManager.registerDriver(new StubDriver());
        }

        Collection<Driver> expectedDrivers = Collections.list(DriverManager.getDrivers());
        ValueAssertions.assertValueEquals(expectedDrivers.size(), n);
        Collection<Driver> drivers = DriverManager.drivers().collect(Collectors.toList());

        ValueAssertions.assertValueEquals(drivers, expectedDrivers);
    }
}
