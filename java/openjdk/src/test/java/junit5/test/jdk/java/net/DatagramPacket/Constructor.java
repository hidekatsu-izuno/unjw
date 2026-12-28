/*
 * Copyright (c) 1997, 2020, Oracle and/or its affiliates. All rights reserved.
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

/* @test
 * @bug 4091803 7021373
 * @summary this tests that the constructor of DatagramPacket rejects
 *          bogus arguments properly.
 * @run testng Constructor
 */

import org.junit.jupiter.api.Assertions;
import java.net.DatagramPacket;
import java.net.InetAddress;
import java.net.InetSocketAddress;




public class Constructor {

    private static final byte[] buf = new byte[128];

    private static final InetAddress LOOPBACK = InetAddress.getLoopbackAddress();
    private static final Class<NullPointerException> NPE = NullPointerException.class;
    private static final Class<IllegalArgumentException> IAE = IllegalArgumentException.class;

    @org.junit.jupiter.api.Test
    public void testNullPacket() {
        Assertions.assertThrows(NPE,
                () -> new DatagramPacket(null, 100));
    }
    @org.junit.jupiter.api.Test
    public void testNull() throws Exception {
        Assertions.assertThrows(NPE, () -> new DatagramPacket(null, 100));
        Assertions.assertThrows(NPE, () -> new DatagramPacket(null, 0, 10));
        Assertions.assertThrows(NPE, () -> new DatagramPacket(null, 0, 10, LOOPBACK, 80));
        Assertions.assertThrows(NPE, () -> new DatagramPacket(null, 10, LOOPBACK, 80));
        Assertions.assertThrows(NPE, () -> new DatagramPacket(null, 0, 10, new InetSocketAddress(80)));
        Assertions.assertThrows(NPE, () -> new DatagramPacket(null, 10, new InetSocketAddress(80)));

        // no Exception expected for null addresses
        new DatagramPacket(buf, 10, null, 0);
        new DatagramPacket(buf, 10, 10, null, 0);
    }

    @org.junit.jupiter.api.Test
    public void testNegativeBufferLength() {
        /* length lesser than buffer length */
        Assertions.assertThrows(IAE,
                () -> new DatagramPacket(buf, -128));
    }

    @org.junit.jupiter.api.Test
    public void testPacketLengthTooLarge() {
        /* length greater than buffer length */
        Assertions.assertThrows(IAE,
                () -> new DatagramPacket(buf, 256));
    }

    @org.junit.jupiter.api.Test
    public void testNegativePortValue() throws Exception {
        /* negative port */
        InetAddress addr = InetAddress.getLocalHost();

        Assertions.assertThrows(IAE,
                () -> new DatagramPacket(buf, 100, addr, -1));
    }

    @org.junit.jupiter.api.Test
    public void testPortValueTooLarge() {
        /* invalid port value */
        Assertions.assertThrows(IAE,
                () -> new DatagramPacket(buf, 128, LOOPBACK, Integer.MAX_VALUE));
    }

    @org.junit.jupiter.api.Test
    public void testSimpleConstructor() {
        int offset = 10;
        int length = 50;
        DatagramPacket pkt = new DatagramPacket(buf, offset, length);

        Assertions.assertFalse((pkt.getData() != buf || pkt.getOffset() != offset ||
                pkt.getLength() != length), "simple constructor failed");
    }

    @org.junit.jupiter.api.Test
    public void testFullConstructor() {
        int offset = 10;
        int length = 50;
        int port = 8080;
        DatagramPacket packet = new DatagramPacket(buf, offset, length, LOOPBACK, port);

        Assertions.assertFalse((packet.getData() != buf || packet.getOffset() != offset ||
                packet.getLength() != length ||
                packet.getAddress() != LOOPBACK ||
                packet.getPort() != port), "full constructor failed");
    }

    @org.junit.jupiter.api.Test
    public void testDefaultValues() {
        DatagramPacket packet = new DatagramPacket(buf, 0);
        Assertions.assertTrue(packet.getAddress() == null);
        Assertions.assertTrue(packet.getPort() == 0);

        DatagramPacket packet1 = new DatagramPacket(buf, 0, 0);
        Assertions.assertTrue(packet1.getAddress() == null);
        Assertions.assertTrue(packet1.getPort() == 0);
    }
}
