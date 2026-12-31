// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SocketImplementationTest {
    private static final InetAddress LOCAL = InetAddress.getLoopbackAddress();

    // Exercise the SPI through its protected interface, using loopback for the transport.
    private abstract static class Endpoint extends SocketImpl {
        Endpoint() { super(); }
        void verifyDefaults() {
            assertNull(getFileDescriptor());
            assertNull(getInetAddress());
            assertEquals(0, getPort());
            assertEquals(0, getLocalPort());
            assertFalse(supportsUrgentData());
            setPerformancePreferences(2, 0, 1);
            assertThrows(IOException.class, this::shutdownInput);
            assertThrows(IOException.class, this::shutdownOutput);
            assertThrows(UnsupportedOperationException.class,
                    () -> setOption(StandardSocketOptions.TCP_NODELAY, true));
            assertThrows(UnsupportedOperationException.class,
                    () -> getOption(StandardSocketOptions.TCP_NODELAY));
        }

        void exchange(Endpoint client, Endpoint peer, int mode) throws IOException {
            try {
                create(true);
                bind(LOCAL, 0);
                listen(1);
                int destination = getLocalPort();
                assertTrue(destination > 0);
                client.create(true);
                switch (mode) {
                    case 0 -> client.connect(LOCAL.getHostAddress(), destination);
                    case 1 -> client.connect(LOCAL, destination);
                    default -> client.connect(new InetSocketAddress(LOCAL, destination), 3000);
                }
                accept(peer);
                assertEquals(LOCAL, client.getInetAddress());
                assertEquals(destination, client.getPort());
                assertEquals(client.getLocalPort(), peer.getPort());
                assertEquals(destination, peer.getLocalPort());
                assertTrue(client.toString().contains("port=" + destination));
                client.getOutputStream().write(new byte[]{10, 20});
                assertArrayEquals(new byte[]{10, 20}, peer.getInputStream().readNBytes(2));
                assertEquals(0, peer.available());
                assertThrows(SocketException.class, () -> client.sendUrgentData(42));
                peer.getOutputStream().write(71);
                assertEquals(71, client.getInputStream().read());
                client.close();
                assertEquals(-1, peer.getInputStream().read());
            } finally {
                try { client.close(); } finally {
                    try { peer.close(); } finally { close(); }
                }
            }
        }
    }

    private static class LocalTransport extends Endpoint {
        private final boolean listener;
        private Socket socket;
        private ServerSocket server;
        LocalTransport(boolean listener) { this.listener = listener; }
        protected void create(boolean stream) throws IOException {
            if (!stream) throw new SocketException("stream required");
            if (listener) server = new ServerSocket();
            else socket = new Socket();
        }
        private void connected(Socket connection) throws SocketException {
            socket = connection;
            socket.setSoTimeout(3000);
            address = socket.getInetAddress();
            port = socket.getPort();
            localport = socket.getLocalPort();
        }
        protected void connect(String name, int target) throws IOException {
            connect(new InetSocketAddress(name, target), 3000);
        }
        protected void connect(InetAddress host, int target) throws IOException {
            connect(new InetSocketAddress(host, target), 3000);
        }
        protected void connect(SocketAddress target, int timeout) throws IOException {
            socket.connect(target, timeout);
            connected(socket);
        }
        protected void bind(InetAddress host, int requested) {
            address = host;
            localport = requested;
        }
        protected void listen(int backlog) throws IOException {
            server.bind(new InetSocketAddress(address, localport), backlog);
            server.setSoTimeout(3000);
            localport = server.getLocalPort();
        }
        protected void accept(SocketImpl other) throws IOException {
            ((LocalTransport) other).connected(server.accept());
        }
        protected InputStream getInputStream() throws IOException { return socket.getInputStream(); }
        protected OutputStream getOutputStream() throws IOException { return socket.getOutputStream(); }
        protected int available() throws IOException { return getInputStream().available(); }
        protected void close() throws IOException {
            if (socket != null) socket.close();
            if (server != null) server.close();
        }
        protected void sendUrgentData(int value) throws IOException {
            if (!supportsUrgentData()) throw new SocketException("urgent data unsupported");
            socket.sendUrgentData(value);
        }
        public Object getOption(int key) throws SocketException {
            if (key != SO_TIMEOUT || socket == null) throw new SocketException();
            return socket.getSoTimeout();
        }
        public void setOption(int key, Object value) throws SocketException {
            if (key != SO_TIMEOUT || socket == null) throw new SocketException();
            socket.setSoTimeout((Integer) value);
        }
    }

    @Test void legacyTimeoutOptionSurvivesRejectedNegativeUpdate() throws Exception {
        var transport = new LocalTransport(false);
        transport.create(true);
        try {
            SocketOptions options = transport;
            options.setOption(SocketOptions.SO_TIMEOUT, 150);
            assertEquals(150, options.getOption(SocketOptions.SO_TIMEOUT));
            assertThrows(IllegalArgumentException.class, () -> options.setOption(SocketOptions.SO_TIMEOUT, -1));
            assertEquals(150, transport.socket.getSoTimeout());
            assertThrows(SocketException.class, () -> options.getOption(SocketOptions.SO_LINGER));
        } finally {
            transport.close();
        }
    }

    @Test void newSocketHasNoDescriptorOrPeerAndRejectsUnsupportedOperations() {
        new LocalTransport(false).verifyDefaults();
    }

    @Test void allConnectFormsExposeTheSamePeerAndEndOfStreamBehavior() throws Exception {
        for (int mode = 0; mode < 3; mode++) {
            new LocalTransport(true).exchange(new LocalTransport(false), new LocalTransport(false), mode);
        }
    }
}
