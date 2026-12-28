/*
 * Copyright (c) 2016, 2021, Oracle and/or its affiliates. All rights reserved.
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

// SunJSSE does not support dynamic system properties, no way to re-use
// system properties in samevm/agentvm mode.

/*
 * @test
 * @bug 8161086
 * @summary DTLS handshaking fails if some messages were lost
 * @modules java.base/sun.security.util
 * @library /test/lib
 * @build DTLSOverDatagram
 *
 * @run main/othervm PacketLossRetransmission client 0 hello_request
 * @run main/othervm PacketLossRetransmission client 1 client_hello
 * @run main/othervm PacketLossRetransmission client 2 server_hello
 * @run main/othervm PacketLossRetransmission client 3 hello_verify_request
 * @run main/othervm -Djdk.tls.client.enableSessionTicketExtension=false PacketLossRetransmission client 4 new_session_ticket
 * @run main/othervm PacketLossRetransmission client 11 certificate
 * @run main/othervm PacketLossRetransmission client 12 server_key_exchange
 * @run main/othervm PacketLossRetransmission client 13 certificate_request
 * @run main/othervm PacketLossRetransmission client 14 server_hello_done
 * @run main/othervm PacketLossRetransmission client 15 certificate_verify
 * @run main/othervm PacketLossRetransmission client 16 client_key_exchange
 * @run main/othervm PacketLossRetransmission client 20 finished
 * @run main/othervm PacketLossRetransmission client 21 certificate_url
 * @run main/othervm PacketLossRetransmission client 22 certificate_status
 * @run main/othervm PacketLossRetransmission client 23 supplemental_data
 * @run main/othervm PacketLossRetransmission client -1 change_cipher_spec
 * @run main/othervm PacketLossRetransmission server 0 hello_request
 * @run main/othervm PacketLossRetransmission server 1 client_hello
 * @run main/othervm PacketLossRetransmission server 2 server_hello
 * @run main/othervm PacketLossRetransmission server 3 hello_verify_request
 * @run main/othervm -Djdk.tls.client.enableSessionTicketExtension=false PacketLossRetransmission server 4 new_session_ticket
 * @run main/othervm PacketLossRetransmission server 11 certificate
 * @run main/othervm PacketLossRetransmission server 12 server_key_exchange
 * @run main/othervm PacketLossRetransmission server 13 certificate_request
 * @run main/othervm PacketLossRetransmission server 14 server_hello_done
 * @run main/othervm PacketLossRetransmission server 15 certificate_verify
 * @run main/othervm PacketLossRetransmission server 16 client_key_exchange
 * @run main/othervm PacketLossRetransmission server 20 finished
 * @run main/othervm PacketLossRetransmission server 21 certificate_url
 * @run main/othervm PacketLossRetransmission server 22 certificate_status
 * @run main/othervm PacketLossRetransmission server 23 supplemental_data
 * @run main/othervm PacketLossRetransmission server -1 change_cipher_spec
 */

import java.util.List;
import java.util.ArrayList;
import java.net.DatagramPacket;
import java.net.SocketAddress;
import javax.net.ssl.SSLEngine;

/**
 * Test that DTLS implementation is able to do retransmission internally
 * automatically if packet get lost.
 */
public class PacketLossRetransmission extends DTLSOverDatagram {
    private static boolean isClient;
    private static byte handshakeType;

    private boolean needPacketLoss = true;

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 0 hello_request")
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] args = {"client", "0", "hello_request"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 1 client_hello")
    @org.junit.jupiter.api.Test
    void regression2() throws Throwable {
        String[] args = {"client", "1", "client_hello"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 2 server_hello")
    @org.junit.jupiter.api.Test
    void regression3() throws Throwable {
        String[] args = {"client", "2", "server_hello"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 3 hello_verify_request")
    @org.junit.jupiter.api.Test
    void regression4() throws Throwable {
        String[] args = {"client", "3", "hello_verify_request"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.tls.client.enableSessionTicketExtension=false PacketLossRetransmission client 4 new_session_ticket")
    @org.junit.jupiter.api.Test
    void regression5() throws Throwable {
        String[] args = {"client", "4", "new_session_ticket"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 11 certificate")
    @org.junit.jupiter.api.Test
    void regression6() throws Throwable {
        String[] args = {"client", "11", "certificate"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 12 server_key_exchange")
    @org.junit.jupiter.api.Test
    void regression7() throws Throwable {
        String[] args = {"client", "12", "server_key_exchange"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 13 certificate_request")
    @org.junit.jupiter.api.Test
    void regression8() throws Throwable {
        String[] args = {"client", "13", "certificate_request"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 14 server_hello_done")
    @org.junit.jupiter.api.Test
    void regression9() throws Throwable {
        String[] args = {"client", "14", "server_hello_done"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 15 certificate_verify")
    @org.junit.jupiter.api.Test
    void regression10() throws Throwable {
        String[] args = {"client", "15", "certificate_verify"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 16 client_key_exchange")
    @org.junit.jupiter.api.Test
    void regression11() throws Throwable {
        String[] args = {"client", "16", "client_key_exchange"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 20 finished")
    @org.junit.jupiter.api.Test
    void regression12() throws Throwable {
        String[] args = {"client", "20", "finished"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 21 certificate_url")
    @org.junit.jupiter.api.Test
    void regression13() throws Throwable {
        String[] args = {"client", "21", "certificate_url"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 22 certificate_status")
    @org.junit.jupiter.api.Test
    void regression14() throws Throwable {
        String[] args = {"client", "22", "certificate_status"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client 23 supplemental_data")
    @org.junit.jupiter.api.Test
    void regression15() throws Throwable {
        String[] args = {"client", "23", "supplemental_data"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission client -1 change_cipher_spec")
    @org.junit.jupiter.api.Test
    void regression16() throws Throwable {
        String[] args = {"client", "-1", "change_cipher_spec"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 0 hello_request")
    @org.junit.jupiter.api.Test
    void regression17() throws Throwable {
        String[] args = {"server", "0", "hello_request"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 1 client_hello")
    @org.junit.jupiter.api.Test
    void regression18() throws Throwable {
        String[] args = {"server", "1", "client_hello"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 2 server_hello")
    @org.junit.jupiter.api.Test
    void regression19() throws Throwable {
        String[] args = {"server", "2", "server_hello"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 3 hello_verify_request")
    @org.junit.jupiter.api.Test
    void regression20() throws Throwable {
        String[] args = {"server", "3", "hello_verify_request"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.tls.client.enableSessionTicketExtension=false PacketLossRetransmission server 4 new_session_ticket")
    @org.junit.jupiter.api.Test
    void regression21() throws Throwable {
        String[] args = {"server", "4", "new_session_ticket"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 11 certificate")
    @org.junit.jupiter.api.Test
    void regression22() throws Throwable {
        String[] args = {"server", "11", "certificate"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 12 server_key_exchange")
    @org.junit.jupiter.api.Test
    void regression23() throws Throwable {
        String[] args = {"server", "12", "server_key_exchange"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 13 certificate_request")
    @org.junit.jupiter.api.Test
    void regression24() throws Throwable {
        String[] args = {"server", "13", "certificate_request"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 14 server_hello_done")
    @org.junit.jupiter.api.Test
    void regression25() throws Throwable {
        String[] args = {"server", "14", "server_hello_done"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 15 certificate_verify")
    @org.junit.jupiter.api.Test
    void regression26() throws Throwable {
        String[] args = {"server", "15", "certificate_verify"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 16 client_key_exchange")
    @org.junit.jupiter.api.Test
    void regression27() throws Throwable {
        String[] args = {"server", "16", "client_key_exchange"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 20 finished")
    @org.junit.jupiter.api.Test
    void regression28() throws Throwable {
        String[] args = {"server", "20", "finished"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 21 certificate_url")
    @org.junit.jupiter.api.Test
    void regression29() throws Throwable {
        String[] args = {"server", "21", "certificate_url"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 22 certificate_status")
    @org.junit.jupiter.api.Test
    void regression30() throws Throwable {
        String[] args = {"server", "22", "certificate_status"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server 23 supplemental_data")
    @org.junit.jupiter.api.Test
    void regression31() throws Throwable {
        String[] args = {"server", "23", "supplemental_data"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm PacketLossRetransmission server -1 change_cipher_spec")
    @org.junit.jupiter.api.Test
    void regression32() throws Throwable {
        String[] args = {"server", "-1", "change_cipher_spec"};
        isClient = args[0].equals("client");
        handshakeType = Byte.parseByte(args[1]);

        PacketLossRetransmission testCase = new PacketLossRetransmission();
        testCase.runTest(testCase);
    }

    @Override
    boolean produceHandshakePackets(SSLEngine engine, SocketAddress socketAddr,
            String side, List<DatagramPacket> packets) throws Exception {

        boolean finished = super.produceHandshakePackets(
                engine, socketAddr, side, packets);

        if (needPacketLoss && (isClient == engine.getUseClientMode())) {
            DatagramPacket packet = getPacket(packets, handshakeType);
            if (packet != null) {
                needPacketLoss = false;

                System.out.println("Loss a packet of handshake messahe");
                packets.remove(packet);
            }
        }

        return finished;
    }
}
