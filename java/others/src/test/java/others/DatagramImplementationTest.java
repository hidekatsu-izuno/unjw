// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.IOException;
import java.net.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class DatagramImplementationTest {
    private static final InetAddress LOCAL = InetAddress.getLoopbackAddress();

    private abstract static class Endpoint extends DatagramSocketImpl {
        Endpoint() { super(); }
        void defaults() throws Exception {
            assertNull(getFileDescriptor());
            assertThrows(SocketException.class, () -> connect(LOCAL, 42));
            assertNull(getFileDescriptor());
            var error = assertThrows(java.io.UncheckedIOException.class, this::disconnect);
            assertInstanceOf(SocketException.class, error.getCause());
            assertEquals(0, getLocalPort());
            assertTrue(supportedOptions().isEmpty());
            assertThrows(UnsupportedOperationException.class, () -> getOption(StandardSocketOptions.SO_RCVBUF));
            assertThrows(UnsupportedOperationException.class, () -> setOption(StandardSocketOptions.SO_RCVBUF, 1024));
        }

        void exchange(Endpoint sender) throws Exception {
            try {
                create();
                bind(0, LOCAL);
                sender.create();
                sender.bind(0, LOCAL);
                var bytes = new byte[]{1, 2, 3, 4};
                sender.send(new DatagramPacket(bytes, 1, 3, LOCAL, getLocalPort()));
                var preview = new DatagramPacket(new byte[2], 2);
                assertEquals(sender.getLocalPort(), peek(LOCAL));
                assertEquals(sender.getLocalPort(), peekData(preview));
                assertEquals(LOCAL, preview.getAddress());
                assertArrayEquals(new byte[]{2, 3}, preview.getData());
                var packet = new DatagramPacket(new byte[5], 1, 4);
                receive(packet);
                assertEquals(3, packet.getLength());
                assertEquals(sender.getLocalPort(), packet.getPort());
                assertArrayEquals(new byte[]{0, 2, 3, 4, 0}, packet.getData());
            } finally {
                sender.close();
                close();
            }
        }

        void multicastOptions() throws Exception {
            try {
                create();
                setTTL((byte) 200);
                assertEquals(200, getTimeToLive());
                setTimeToLive(250);
                assertEquals(250, Byte.toUnsignedInt(getTTL()));
                assertThrows(IllegalArgumentException.class, () -> setTimeToLive(256));
                assertEquals(250, getTimeToLive());
                var address = new InetSocketAddress(LOCAL, 1);
                assertThrows(SocketException.class, () -> join(LOCAL));
                assertThrows(SocketException.class, () -> leave(LOCAL));
                assertThrows(SocketException.class, () -> joinGroup(address, null));
                assertThrows(SocketException.class, () -> leaveGroup(address, null));
            } finally {
                close();
            }
        }
    }

    private static class Transport extends Endpoint {
        private MulticastSocket socket;
        private DatagramPacket pending;
        protected void create() throws SocketException {
            try {
                socket = new MulticastSocket(null);
                socket.setSoTimeout(3000);
            } catch (IOException e) {
                throw new SocketException(e.getMessage(), e);
            }
        }
        protected void bind(int port, InetAddress local) throws SocketException {
            socket.bind(new InetSocketAddress(local, port));
            localPort = socket.getLocalPort();
        }
        protected void send(DatagramPacket packet) throws IOException { socket.send(packet); }
        private DatagramPacket next() throws IOException {
            if (pending == null) {
                var packet = new DatagramPacket(new byte[65535], 65535);
                socket.receive(packet);
                pending = packet;
            }
            return pending;
        }
        protected int peek(InetAddress ignored) throws IOException { return next().getPort(); }
        protected int peekData(DatagramPacket packet) throws IOException {
            var source = next();
            int length = Math.min(packet.getLength(), source.getLength());
            System.arraycopy(source.getData(), source.getOffset(), packet.getData(), packet.getOffset(), length);
            packet.setLength(length);
            packet.setSocketAddress(source.getSocketAddress());
            return source.getPort();
        }
        protected void receive(DatagramPacket packet) throws IOException {
            peekData(packet);
            pending = null;
        }
        protected void setTTL(byte ttl) throws IOException { socket.setTTL(ttl); }
        protected byte getTTL() throws IOException { return socket.getTTL(); }
        protected void setTimeToLive(int ttl) throws IOException { socket.setTimeToLive(ttl); }
        protected int getTimeToLive() throws IOException { return socket.getTimeToLive(); }
        protected void join(InetAddress address) throws IOException { socket.joinGroup(address); }
        protected void leave(InetAddress address) throws IOException { socket.leaveGroup(address); }
        protected void joinGroup(SocketAddress address, NetworkInterface net) throws IOException {
            socket.joinGroup(address, net);
        }
        protected void leaveGroup(SocketAddress address, NetworkInterface net) throws IOException {
            socket.leaveGroup(address, net);
        }
        protected void close() { if (socket != null) socket.close(); }
        public Object getOption(int key) throws SocketException { throw new SocketException(); }
        public void setOption(int key, Object value) throws SocketException { throw new SocketException(); }
    }

    @Test void defaultConnectAndDisconnectDoNotAllocateADescriptor() throws Exception {
        new Transport().defaults();
    }

    @Test void shortPreviewLeavesTheEntirePacketForReceive() throws Exception {
        new Transport().exchange(new Transport());
    }

    @Test void multicastTimeToLiveIsUnsignedAndUnicastGroupsAreRejected() throws Exception {
        new Transport().multicastOptions();
    }
}
