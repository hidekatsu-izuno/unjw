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
 * @summary Check ExtendedSocketOption NAPI_ID support for AsynchronousSocketChannel and
 *          AsynchronousServerSocketChannel
 * @run testng AsynchronousSocketChannelNAPITest
 * @run testng/othervm -Djava.net.preferIPv4Stack=true AsynchronousSocketChannelNAPITest
 */

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import jdk.test.lib.net.IPSupport;
import org.opentest4j.TestAbortedException;



import java.io.IOException;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.SocketException;
import java.nio.ByteBuffer;
import java.nio.channels.AsynchronousServerSocketChannel;
import java.nio.channels.AsynchronousSocketChannel;


import static jdk.net.ExtendedSocketOptions.SO_INCOMING_NAPI_ID;

@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class AsynchronousSocketChannelNAPITest {
    private InetAddress hostAddr;
    private static final Class<SocketException> SE = SocketException.class;
    private static final Class<IllegalArgumentException> IAE = IllegalArgumentException.class;
    private static final Class<UnsupportedOperationException> UOE = UnsupportedOperationException.class;

    @org.junit.jupiter.api.BeforeAll
    public void setup() throws IOException {
        IPSupport.throwSkippedExceptionIfNonOperational();
        try (var sc = AsynchronousSocketChannel.open();
             var ssc = AsynchronousServerSocketChannel.open()) {
            if (!sc.supportedOptions().contains(SO_INCOMING_NAPI_ID)) {
                Assertions.assertThrows(UOE, () -> sc.getOption(SO_INCOMING_NAPI_ID));
                Assertions.assertThrows(UOE, () -> sc.setOption(SO_INCOMING_NAPI_ID, 42));
                Assertions.assertThrows(UOE, () -> sc.setOption(SO_INCOMING_NAPI_ID, null));
                Assertions.assertThrows(UOE, () -> ssc.getOption(SO_INCOMING_NAPI_ID));
                Assertions.assertThrows(UOE, () -> ssc.setOption(SO_INCOMING_NAPI_ID, 42));
                Assertions.assertThrows(UOE, () -> ssc.setOption(SO_INCOMING_NAPI_ID, null));
                throw new TestAbortedException("NAPI ID not supported on this system");
            }
        }
        hostAddr = InetAddress.getLocalHost();
    }

    @org.junit.jupiter.api.Test
    public void testSetGetOptionSocketChannel() throws IOException {
        try (var sc = AsynchronousSocketChannel.open()) {
            ValueAssertions.assertValueEquals((int) sc.getOption(SO_INCOMING_NAPI_ID), 0);
            Assertions.assertThrows(SE, () -> sc.setOption(SO_INCOMING_NAPI_ID, 42));
            Assertions.assertThrows(IAE, () -> sc.setOption(SO_INCOMING_NAPI_ID, null));
        }
    }

    @org.junit.jupiter.api.Test
    public void testSetGetOptionServerSocketChannel() throws IOException {
        try (var ssc = AsynchronousServerSocketChannel.open()) {
            ValueAssertions.assertValueEquals((int) ssc.getOption(SO_INCOMING_NAPI_ID), 0);
            Assertions.assertThrows(SE, () -> ssc.setOption(SO_INCOMING_NAPI_ID, 42));
            Assertions.assertThrows(IAE, () -> ssc.setOption(SO_INCOMING_NAPI_ID, null));
        }
    }

    @org.junit.jupiter.api.Test
    public void testSocketChannel() throws Exception {
        int socketID, clientID, originalClientID = 0;
        boolean initialRun = true;
        try (var ss = AsynchronousServerSocketChannel.open()) {
            ss.bind(new InetSocketAddress(hostAddr, 0));

            try (var c = AsynchronousSocketChannel.open()) {
                c.connect(ss.getLocalAddress()).get();

                try (var s = ss.accept().get()) {
                    ValueAssertions.assertValueEquals((int) s.getOption(SO_INCOMING_NAPI_ID), 0);

                    for (int i = 0; i < 10; i++) {
                        s.write(ByteBuffer.wrap("test".getBytes()));

                        socketID = s.getOption(SO_INCOMING_NAPI_ID);
                        ValueAssertions.assertValueEquals(socketID, 0, "AsynchronousSocketChannel: Sender");

                        c.read(ByteBuffer.allocate(128)).get();
                        clientID = ss.getOption(SO_INCOMING_NAPI_ID);

                        // check ID remains consistent
                        if (initialRun) {
                            Assertions.assertTrue(clientID >= 0, "AsynchronousSocketChannel: Receiver");
                            initialRun = false;
                            originalClientID = clientID;
                        } else {
                            ValueAssertions.assertValueEquals(clientID, originalClientID);
                        }
                    }
                }
            }
        }
    }
}
