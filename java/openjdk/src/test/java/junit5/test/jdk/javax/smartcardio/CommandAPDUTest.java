/*
 * Copyright (c) 2007, 2017, Oracle and/or its affiliates. All rights reserved.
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
 * @test
 * @bug 8049021
 * @summary Test different constructors for CommandAPDU and check CLA,INS,NC,NE,
 * P1,and P2
 * @run testng CommandAPDUTest
 */
import openjdk.ValueAssertions;
import java.nio.ByteBuffer;
import javax.smartcardio.CommandAPDU;




@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class CommandAPDUTest {

    static final byte[] C1 = {(byte) 0x00, (byte) 0xA4, (byte) 0x04,
        (byte) 0x00, (byte) 0x07, (byte) 0xA0, (byte) 0x00, (byte) 0x00,
        (byte) 0x00, (byte) 0x62, (byte) 0x81, (byte) 0x01, (byte) 0x00};
    static int cla, ins, nc, ne, p1, p2;
    static byte[] apdu, data;
    static CommandAPDU cm1, cm2, cm3, cm4, cm5, cm6, cm7, cm8, cm9;

    @org.junit.jupiter.api.BeforeAll
    public static void setUpClass() throws Exception {
        //expected values of apdu, data, headers, nc, ne
        CommandAPDU capdu = new CommandAPDU(C1);
        apdu = capdu.getBytes();
        data = capdu.getData();

        cla = capdu.getCLA();
        if (cla != (C1[0] & 0xff)) {
            throw new RuntimeException("Failure: cla is not right");
        }

        ins = capdu.getINS();
        if (ins != (C1[1] & 0xff)) {
            throw new RuntimeException("Failure: ins is not right");
        }

        p1 = capdu.getP1();
        if (p1 != (C1[2] & 0xff)) {
            throw new RuntimeException("Failure: p1 is not right");
        }

        p2 = capdu.getP2();
        if (p2 != (C1[3] & 0xff)) {
            throw new RuntimeException("Failure: p2 is not right");
        }

        nc = capdu.getNc();
        ne = capdu.getNe();

        //Test on following constructors
        cm1 = new CommandAPDU(apdu);
        cm2 = new CommandAPDU(cla, ins, p1, p2);
        cm3 = new CommandAPDU(cla, ins, p1, p2, data);
        cm4 = new CommandAPDU(cla, ins, p1, p2, data, ne);
        cm5 = new CommandAPDU(cla, ins, p1, p2, ne);
        cm6 = new CommandAPDU(ByteBuffer.wrap(apdu));
        cm7 = new CommandAPDU(apdu, 0, apdu.length);
        cm8 = new CommandAPDU(cla, ins, p1, p2, data, 0, nc);
        cm9 = new CommandAPDU(cla, ins, p1, p2, data, 0, nc, ne);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider1")
    public  void testHeaders(CommandAPDU cm) {
        ValueAssertions.assertValueEquals(cla, cm.getCLA());
        ValueAssertions.assertValueEquals(ins, cm.getINS());
        ValueAssertions.assertValueEquals(p1, cm.getP1());
        ValueAssertions.assertValueEquals(p2, cm.getP2());
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider2")
    public  void testAPDU(CommandAPDU cm) {
        ValueAssertions.assertValueEquals(apdu, cm.getBytes());
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider3")
    public  void testData(CommandAPDU cm) {
        ValueAssertions.assertValueEquals(data, cm.getData());
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider3")
    public  void testNC(CommandAPDU cm) {
        ValueAssertions.assertValueEquals(nc, cm.getNc());
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("provider4")
    public  void testNE(CommandAPDU cm) {
        ValueAssertions.assertValueEquals(ne, cm.getNe());
    }

    
    public Object[][] provider1() {
        return new Object[][]{{cm1}, {cm2}, {cm3}, {cm4}, {cm5}, {cm6}, {cm7},
        {cm8}, {cm9}};
    }

    
    public Object[][] provider2() {
        return new Object[][]{{cm1}, {cm6}, {cm7}};
    }

    
    public Object[][] provider3() {
        return new Object[][]{{cm1}, {cm3}, {cm4}, {cm6}, {cm7}, {cm8}, {cm9}};
    }

    
    public Object[][] provider4() {
        return new Object[][]{{cm1}, {cm4}, {cm5}, {cm6}, {cm7}, {cm9}};
    }

}
