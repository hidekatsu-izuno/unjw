// SPDX-License-Identifier: Apache-2.0
package others;

import java.net.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class LocalSocketBehaviorTest {
    private static final InetAddress LOOPBACK = InetAddress.getLoopbackAddress();

    @Test void datagramPeerAndBufferOptionsSurviveConnection() throws Exception {
        try (var socket = new DatagramSocket(0); var peer = new DatagramSocket(0, LOOPBACK)) {
            assertNull(socket.getInetAddress());
            assertNull(socket.getRemoteSocketAddress());
            assertThrows(IllegalArgumentException.class, () -> socket.setReceiveBufferSize(0));
            assertThrows(IllegalArgumentException.class, () -> socket.setSendBufferSize(-1));
            socket.setSendBufferSize(4096);
            socket.setReceiveBufferSize(4096);
            socket.setTrafficClass(0x10);
            assertTrue(socket.getSendBufferSize() >= 4096);
            assertTrue(socket.getReceiveBufferSize() >= 4096);
            assertEquals(socket.getOption(StandardSocketOptions.IP_TOS), socket.getTrafficClass());
            assertThrows(IllegalArgumentException.class, () -> socket.setTrafficClass(256));
            socket.connect(peer.getLocalSocketAddress());
            assertEquals(LOOPBACK, socket.getInetAddress());
            assertEquals(peer.getLocalSocketAddress(), socket.getRemoteSocketAddress());
            socket.disconnect();
            assertNull(socket.getRemoteSocketAddress());
        }
    }

    @Test void groupOperationsRejectUnicastAndForeignAddresses() throws Exception {
        class Other extends SocketAddress { Other() { super(); } }
        var local = NetworkInterface.getByInetAddress(LOOPBACK);
        var address = new InetSocketAddress(LOOPBACK, 0);
        try (var socket = new DatagramSocket(0)) {
            assertThrows(SocketException.class, () -> socket.joinGroup(address, local));
            assertThrows(SocketException.class, () -> socket.leaveGroup(address, local));
            assertThrows(IllegalArgumentException.class, () -> socket.joinGroup(new Other(), local));
            assertThrows(IllegalArgumentException.class, () -> socket.leaveGroup(new Other(), local));
        }
    }

    @Test @SuppressWarnings("deprecation")
    void outgoingInterfaceResolvesToLoopbackWithoutSendingPackets() throws Exception {
        try (var automatic = new MulticastSocket(); var ephemeral = new MulticastSocket(0)) {
            for (var socket : List.of(automatic, ephemeral)) {
                assertTrue(socket.isBound());
                socket.setInterface(LOOPBACK);
                assertEquals(LOOPBACK, socket.getInterface());
                assertEquals(NetworkInterface.getByInetAddress(LOOPBACK), socket.getNetworkInterface());
            }
        }
    }

    @Test void loopbackBindingHasNoBroadcastAddress() throws Exception {
        var local = NetworkInterface.networkInterfaces()
                .filter(n -> n.inetAddresses().anyMatch(LOOPBACK::equals)).findFirst().orElseThrow();
        assertTrue(local.isLoopback());
        assertTrue(local.toString().contains(local.getName()));
        assertEquals(Collections.list(local.getSubInterfaces()), local.subInterfaces().toList());
        var address = local.getInterfaceAddresses().stream().filter(a -> a.getAddress().equals(LOOPBACK))
                .findFirst().orElseThrow();
        assertNull(address.getBroadcast());
        assertTrue(address.toString().contains("/" + address.getNetworkPrefixLength()));
    }

    @Test void listeningSocketTimeoutChangesWithoutAcceptingConnections() throws Exception {
        try (var socket = new ServerSocket(0, 1)) {
            assertEquals(0, socket.getSoTimeout());
            socket.setSoTimeout(150);
            assertEquals(150, socket.getSoTimeout());
            assertThrows(IllegalArgumentException.class, () -> socket.setSoTimeout(-1));
            assertEquals(150, socket.getSoTimeout());
        }
    }
}
