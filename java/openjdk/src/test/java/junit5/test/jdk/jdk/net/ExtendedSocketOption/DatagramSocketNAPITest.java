/*
 * Copyright (c) 2020, Oracle and/or its affiliates. All rights reserved.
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
 * @bug 8243099
 * @library /test/lib
 * @modules jdk.net
 * @summary Check ExtendedSocketOption NAPI_ID support for DatagramSocket
 * @run testng DatagramSocketNAPITest
 * @run testng/othervm -Djava.net.preferIPv4Stack=true DatagramSocketNAPITest
 */

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.io.IOException;
import java.net.DatagramSocket;
import java.net.DatagramPacket;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.SocketException;

import jdk.test.lib.net.IPSupport;
import org.opentest4j.TestAbortedException;



import static jdk.net.ExtendedSocketOptions.SO_INCOMING_NAPI_ID;

@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class DatagramSocketNAPITest {
    private InetAddress hostAddr;
    private static final Class<SocketException> SE = SocketException.class;
    private static final Class<IllegalArgumentException> IAE = IllegalArgumentException.class;
    private static final Class<UnsupportedOperationException> UOE = UnsupportedOperationException.class;

    @org.junit.jupiter.api.BeforeAll
    public void setup() throws IOException {
        IPSupport.throwSkippedExceptionIfNonOperational();
        try (var ds = new DatagramSocket()) {
            if (!ds.supportedOptions().contains(SO_INCOMING_NAPI_ID)) {
                Assertions.assertThrows(UOE, () -> ds.getOption(SO_INCOMING_NAPI_ID));
                Assertions.assertThrows(UOE, () -> ds.setOption(SO_INCOMING_NAPI_ID, 42));
                Assertions.assertThrows(UOE, () -> ds.setOption(SO_INCOMING_NAPI_ID, null));
                throw new TestAbortedException("NAPI ID not supported on this system");
            }
        }
        hostAddr = InetAddress.getLocalHost();
    }

    @org.junit.jupiter.api.Test
    public void testSetGetOptionDatagramSocket() throws IOException {
        try (var ds = new DatagramSocket()) {
            ValueAssertions.assertValueEquals((int) ds.getOption(SO_INCOMING_NAPI_ID), 0);
            Assertions.assertThrows(SE, () -> ds.setOption(SO_INCOMING_NAPI_ID, 42));
            Assertions.assertThrows(IAE, () -> ds.setOption(SO_INCOMING_NAPI_ID, null));
        }
    }

    @org.junit.jupiter.api.Test
    public void testDatagramSocket() throws Exception {
        int senderID, receiverID, tempID = 0;
        boolean initialRun = true;
        try (var r = new DatagramSocket(new InetSocketAddress(hostAddr, 0))) {
            var port = r.getLocalPort();
            var addr = new InetSocketAddress(hostAddr, port);

            try (var s = new DatagramSocket()) {
                var sendPkt = new DatagramPacket(new byte[128], 128, addr);
                for (int i = 0; i < 10; i++) {
                    s.send(sendPkt);
                    senderID = s.getOption(SO_INCOMING_NAPI_ID);
                    ValueAssertions.assertValueEquals(senderID, 0, "DatagramSocket: Sender");

                    var receivePkt = new DatagramPacket(new byte[128], 128);
                    r.receive(receivePkt);
                    receiverID = r.getOption(SO_INCOMING_NAPI_ID);

                    // check ID remains consistent
                    if (initialRun) {
                        Assertions.assertTrue(receiverID >= 0, "DatagramSocket: Receiver");
                    } else {
                        ValueAssertions.assertValueEquals(receiverID, tempID);
                        initialRun = false;
                    }
                    tempID = receiverID;
                }
            }
        }
    }
}
