/*
 * Copyright (c) 2018, Oracle and/or its affiliates. All rights reserved.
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
 * @bug 4675045 8198753
 * @summary Test DatagramChannel send exceptions
 * @library ..
 * @run testng SendExceptions
 */

import java.io.*;
import java.net.*;
import java.nio.*;
import java.nio.channels.*;



import static org.testng.Assert.*;

@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class SendExceptions {
    static DatagramChannel sndChannel;
    static DatagramChannel rcvChannel;
    static InetSocketAddress sender;
    static InetSocketAddress receiver;
    static ByteBuffer buf = ByteBuffer.allocate(17);

    @org.junit.jupiter.api.BeforeAll
    public static void setup() throws Exception {
        sndChannel = DatagramChannel.open();
        sndChannel.bind(null);
        InetAddress address = InetAddress.getLocalHost();
        if (address.isLoopbackAddress()) {
            address = InetAddress.getLoopbackAddress();
        }
        sender = new InetSocketAddress(address,
            sndChannel.socket().getLocalPort());

        rcvChannel = DatagramChannel.open();
        rcvChannel.bind(null);
        receiver = new InetSocketAddress(address,
            rcvChannel.socket().getLocalPort());
    }

    @org.junit.jupiter.api.Test
    public  void unsupportedAddressTypeException() throws Exception {
        org.junit.jupiter.api.Assertions.assertThrows(UnsupportedAddressTypeException.class, () -> {
            rcvChannel.connect(sender);
            sndChannel.send(buf, new SocketAddress() {});
        });
    }

    @org.junit.jupiter.api.Test
    public  void unresolvedAddressException() throws Exception {
        org.junit.jupiter.api.Assertions.assertThrows(UnresolvedAddressException.class, () -> {
            String host = TestUtil.UNRESOLVABLE_HOST;
            InetSocketAddress unresolvable = new InetSocketAddress (host, 37);
            sndChannel.send(buf, unresolvable);
        });
    }

    @org.junit.jupiter.api.Test
    public  void alreadyConnectedException() throws Exception {
        org.junit.jupiter.api.Assertions.assertThrows(AlreadyConnectedException.class, () -> {
            sndChannel.connect(receiver);
            InetSocketAddress random = new InetSocketAddress(0);
            sndChannel.send(buf, random);
        });
    }

    @org.junit.jupiter.api.AfterAll
    public static void cleanup() throws Exception {
        rcvChannel.close();
        sndChannel.close();
    }
}
