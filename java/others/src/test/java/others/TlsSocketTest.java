// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.*;
import java.util.*;
import javax.net.*;
import javax.net.ssl.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class TlsSocketTest {
    static class PlainSocketFactory extends SocketFactory {
        final SocketFactory delegate;
        PlainSocketFactory(SocketFactory delegate) { super(); this.delegate = delegate; }
        public Socket createSocket(String host, int port) throws IOException, UnknownHostException {
            return delegate.createSocket(host, port);
        }
        public Socket createSocket(String host, int port, InetAddress localHost, int localPort)
                throws IOException, UnknownHostException {
            return delegate.createSocket(host, port, localHost, localPort);
        }
        public Socket createSocket(InetAddress host, int port) throws IOException {
            return delegate.createSocket(host, port);
        }
        public Socket createSocket(InetAddress address, int port, InetAddress localAddress, int localPort)
                throws IOException {
            return delegate.createSocket(address, port, localAddress, localPort);
        }
    }

    static class SecureSocketFactory extends SSLSocketFactory {
        final SSLSocketFactory delegate;
        SecureSocketFactory(SSLSocketFactory delegate) { super(); this.delegate = delegate; }
        public String[] getDefaultCipherSuites() { return delegate.getDefaultCipherSuites(); }
        public String[] getSupportedCipherSuites() { return delegate.getSupportedCipherSuites(); }
        public Socket createSocket(Socket s, String host, int port, boolean autoClose) throws IOException {
            return delegate.createSocket(s, host, port, autoClose);
        }
        public Socket createSocket(String host, int port) throws IOException, UnknownHostException {
            return delegate.createSocket(host, port);
        }
        public Socket createSocket(String host, int port, InetAddress localHost, int localPort)
                throws IOException, UnknownHostException {
            return delegate.createSocket(host, port, localHost, localPort);
        }
        public Socket createSocket(InetAddress host, int port) throws IOException {
            return delegate.createSocket(host, port);
        }
        public Socket createSocket(InetAddress address, int port, InetAddress localAddress, int localPort)
                throws IOException {
            return delegate.createSocket(address, port, localAddress, localPort);
        }
    }

    static class PlainServerSocketFactory extends ServerSocketFactory {
        final ServerSocketFactory delegate;
        PlainServerSocketFactory(ServerSocketFactory delegate) { super(); this.delegate = delegate; }
        public ServerSocket createServerSocket(int port) throws IOException {
            return delegate.createServerSocket(port);
        }
        public ServerSocket createServerSocket(int port, int backlog) throws IOException {
            return delegate.createServerSocket(port, backlog);
        }
        public ServerSocket createServerSocket(int port, int backlog, InetAddress ifAddress) throws IOException {
            return delegate.createServerSocket(port, backlog, ifAddress);
        }
    }

    static class SecureServerSocketFactory extends SSLServerSocketFactory {
        final SSLServerSocketFactory delegate;
        SecureServerSocketFactory(SSLServerSocketFactory delegate) { super(); this.delegate = delegate; }
        public String[] getDefaultCipherSuites() { return delegate.getDefaultCipherSuites(); }
        public String[] getSupportedCipherSuites() { return delegate.getSupportedCipherSuites(); }
        public ServerSocket createServerSocket(int port) throws IOException {
            return delegate.createServerSocket(port);
        }
        public ServerSocket createServerSocket(int port, int backlog) throws IOException {
            return delegate.createServerSocket(port, backlog);
        }
        public ServerSocket createServerSocket(int port, int backlog, InetAddress ifAddress) throws IOException {
            return delegate.createServerSocket(port, backlog, ifAddress);
        }
    }

    static class Listener extends SSLServerSocket {
        final SSLServerSocket delegate = (SSLServerSocket) SSLServerSocketFactory.getDefault().createServerSocket();
        Listener() throws IOException { super(); }
        Listener(int port) throws IOException { super(port); }
        Listener(int port, int backlog) throws IOException { super(port, backlog); }
        Listener(int port, int backlog, InetAddress bind) throws IOException { super(port, backlog, bind); }
        public void close() throws IOException { try { delegate.close(); } finally { super.close(); } }
        public String[] getEnabledCipherSuites() { return delegate.getEnabledCipherSuites(); }
        public void setEnabledCipherSuites(String[] suites) { delegate.setEnabledCipherSuites(suites); }
        public String[] getSupportedCipherSuites() { return delegate.getSupportedCipherSuites(); }
        public String[] getSupportedProtocols() { return delegate.getSupportedProtocols(); }
        public String[] getEnabledProtocols() { return delegate.getEnabledProtocols(); }
        public void setEnabledProtocols(String[] protocols) { delegate.setEnabledProtocols(protocols); }
        public void setNeedClientAuth(boolean need) { delegate.setNeedClientAuth(need); }
        public boolean getNeedClientAuth() { return delegate.getNeedClientAuth(); }
        public void setWantClientAuth(boolean want) { delegate.setWantClientAuth(want); }
        public boolean getWantClientAuth() { return delegate.getWantClientAuth(); }
        public void setUseClientMode(boolean mode) { delegate.setUseClientMode(mode); }
        public boolean getUseClientMode() { return delegate.getUseClientMode(); }
        public void setEnableSessionCreation(boolean flag) { delegate.setEnableSessionCreation(flag); }
        public boolean getEnableSessionCreation() { return delegate.getEnableSessionCreation(); }
    }

    static class Connection extends SSLSocket {
        final SSLSocket delegate = (SSLSocket) SSLSocketFactory.getDefault().createSocket();
        Connection() throws IOException { super(); }
        Connection(String host, int port) throws IOException { super(host, port); }
        Connection(InetAddress host, int port) throws IOException { super(host, port); }
        Connection(String host, int port, InetAddress local, int localPort) throws IOException { super(host, port, local, localPort); }
        Connection(InetAddress host, int port, InetAddress local, int localPort) throws IOException { super(host, port, local, localPort); }
        public void close() throws IOException { try { delegate.close(); } finally { super.close(); } }
        public String[] getSupportedCipherSuites() { return delegate.getSupportedCipherSuites(); }
        public String[] getEnabledCipherSuites() { return delegate.getEnabledCipherSuites(); }
        public void setEnabledCipherSuites(String[] suites) { delegate.setEnabledCipherSuites(suites); }
        public String[] getSupportedProtocols() { return delegate.getSupportedProtocols(); }
        public String[] getEnabledProtocols() { return delegate.getEnabledProtocols(); }
        public void setEnabledProtocols(String[] protocols) { delegate.setEnabledProtocols(protocols); }
        public SSLSession getSession() { return delegate.getSession(); }
        public void addHandshakeCompletedListener( HandshakeCompletedListener listener) {
            delegate.addHandshakeCompletedListener(listener);
        }
        public void removeHandshakeCompletedListener( HandshakeCompletedListener listener) {
            delegate.removeHandshakeCompletedListener(listener);
        }
        public void startHandshake() throws IOException { delegate.startHandshake(); }
        public void setUseClientMode(boolean mode) { delegate.setUseClientMode(mode); }
        public boolean getUseClientMode() { return delegate.getUseClientMode(); }
        public void setNeedClientAuth(boolean need) { delegate.setNeedClientAuth(need); }
        public boolean getNeedClientAuth() { return delegate.getNeedClientAuth(); }
        public void setWantClientAuth(boolean want) { delegate.setWantClientAuth(want); }
        public boolean getWantClientAuth() { return delegate.getWantClientAuth(); }
        public void setEnableSessionCreation(boolean flag) { delegate.setEnableSessionCreation(flag); }
        public boolean getEnableSessionCreation() { return delegate.getEnableSessionCreation(); }
    }

    static class LoopbackName extends SNIMatcher {
        LoopbackName() { super(StandardConstants.SNI_HOST_NAME); }
        public boolean matches(SNIServerName name) {
            return name.getType() == getType() && new SNIHostName("localhost").equals(name);
        }
    }

    @Test void parametersApplyToEachSocketWithoutChangingFactoryDefaults() throws Exception {
        var secure = new SecureSocketFactory((SSLSocketFactory) SSLSocketFactory.getDefault());
        var servers = new SecureServerSocketFactory((SSLServerSocketFactory) SSLServerSocketFactory.getDefault());
        assertTrue(secure.getDefaultCipherSuites().length > 1);
        assertTrue(servers.getSupportedCipherSuites().length > 1);
        try (var socket = new Connection(); var listener = new Listener()) {
            assertFalse(socket.isConnected());
            assertFalse(listener.isBound());
            var config = listener.getSSLParameters();
            config.setNeedClientAuth(true);
            var matcher = new LoopbackName();
            assertTrue(matcher.matches(new SNIHostName("LOCALHOST")));
            assertFalse(matcher.matches(new SNIHostName("other.invalid")));
            config.setSNIMatchers(List.of(matcher));
            listener.setSSLParameters(config);
            assertTrue(listener.getNeedClientAuth());
            assertFalse(socket.getNeedClientAuth());
            String suite = secure.getDefaultCipherSuites()[0];
            socket.setSSLParameters(new SSLParameters(new String[]{suite}));
            assertArrayEquals(new String[]{suite}, socket.getEnabledCipherSuites());
            assertTrue(secure.getDefaultCipherSuites().length > 1);
        }
        assertThrows(IllegalArgumentException.class, () -> new Listener(-1));
        assertThrows(IllegalArgumentException.class, () -> new Listener(65536, 1));
    }

    @Test void localAndRemoteAddressOverloadsBindEphemeralLoopbackPorts() throws Exception {
        var loopback = InetAddress.getByName("127.0.0.1");
        try (var listener = new Listener(0, 4, loopback)) {
            listener.setSoTimeout(5000);
            int port = listener.getLocalPort();
            for (int i = 0; i < 4; i++) {
                try (var connection = switch (i) {
                    case 0 -> new Connection(loopback, port);
                    case 1 -> new Connection("127.0.0.1", port);
                    case 2 -> new Connection(loopback, port, loopback, 0);
                    default -> new Connection("127.0.0.1", port, loopback, 0);
                }; var peer = listener.accept()) {
                    assertEquals(connection.getLocalSocketAddress(), peer.getRemoteSocketAddress());
                    assertEquals(listener.getLocalSocketAddress(), connection.getRemoteSocketAddress());
                }
            }
        }
    }

    @Test void baseFactoriesRequireAnAddressAndDeclineConsumedStreamLayering() throws Exception {
        var plain = new PlainSocketFactory(SocketFactory.getDefault());
        var servers = new PlainServerSocketFactory(ServerSocketFactory.getDefault());
        var secure = new SecureSocketFactory((SSLSocketFactory) SSLSocketFactory.getDefault());
        assertThrows(SocketException.class, plain::createSocket);
        assertThrows(SocketException.class, servers::createServerSocket);
        var address = InetAddress.getLoopbackAddress();
        try (var listener = servers.createServerSocket(0, 1, address);
             var client = plain.createSocket(address, listener.getLocalPort());
             var peer = listener.accept()) {
            SSLSocketFactory factory = secure;
            assertThrows(UnsupportedOperationException.class,
                    () -> factory.createSocket(peer, InputStream.nullInputStream(), true));
            assertFalse(peer.isClosed());
            assertTrue(client.isConnected());
        }
    }
}
