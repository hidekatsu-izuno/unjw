/*
 * Copyright (c) 2020, 2024, Oracle and/or its affiliates. All rights reserved.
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






import org.junit.jupiter.api.Assertions;
import java.io.IOException;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.SocketException;
import java.nio.ByteBuffer;
import java.nio.channels.DatagramChannel;
import java.util.ArrayList;
import java.util.List;

import static java.net.StandardProtocolFamily.INET;
import static java.net.StandardProtocolFamily.INET6;
import static jdk.test.lib.net.IPSupport.hasIPv4;
import static jdk.test.lib.net.IPSupport.hasIPv6;

/*
 * @test
 * @bug 8236105 8240533
 * @library /test/lib
 * @build jdk.test.lib.net.IPSupport
 * @summary Check that DatagramChannel throws expected Exception when sending to port 0
 * @run testng/othervm SendPortZero
 * @run testng/othervm -Djava.net.preferIPv4Stack=true SendPortZero
 */

@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class SendPortZero {
    private ByteBuffer buf;
    private List<Object[]> channels;
    private InetSocketAddress loopbackZeroAddr, wildcardZeroAddr;
    private DatagramChannel datagramChannel, datagramChannelIPv4, datagramChannelIPv6;

    private static final Class<SocketException> SE = SocketException.class;

    @org.junit.jupiter.api.BeforeAll
    public void setUp() throws IOException {
        buf = ByteBuffer.wrap("test".getBytes());

        wildcardZeroAddr = new InetSocketAddress(0);
        loopbackZeroAddr = new InetSocketAddress(InetAddress.getLoopbackAddress(), 0);

        channels = new ArrayList<>();

        datagramChannel = DatagramChannel.open();
        channels.add(new Object[]{datagramChannel});
        if (hasIPv4()) {
            datagramChannelIPv4 = DatagramChannel.open(INET);
            channels.add(new Object[]{datagramChannelIPv4});
        }
        if (hasIPv6()) {
            datagramChannelIPv6 = DatagramChannel.open(INET6);
            channels.add(new Object[]{datagramChannelIPv6});
        }
    }

    
    public Object[][] variants() {
        return channels.toArray(Object[][]::new);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("variants")
    public void testChannelSend(DatagramChannel dc) {
        Assertions.assertThrows(SE, () -> dc.send(buf, loopbackZeroAddr));
        Assertions.assertThrows(SE, () -> dc.send(buf, wildcardZeroAddr));
    }

    @org.junit.jupiter.api.AfterAll
    public void tearDown() throws IOException {
        for(Object[] ch : channels) {
            ((DatagramChannel)ch[0]).close();
        }
    }
}
