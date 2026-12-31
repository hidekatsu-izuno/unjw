// SPDX-License-Identifier: Apache-2.0
package others;

import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.function.BiFunction;
import javax.net.ssl.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class TlsConfigurationTest {
    private SSLContext context() throws Exception {
        var context = SSLContext.getInstance("TLS");
        context.init(null, null, null);
        return context;
    }

    @Test void hostNamesCompareWithoutCaseButPreserveOriginalEncoding() {
        byte[] bytes = "Api.Example".getBytes(StandardCharsets.US_ASCII);
        SNIHostName name = new SNIHostName(bytes);
        bytes[0] = 'z';
        assertEquals("Api.Example", name.getAsciiName());
        SNIHostName lower = new SNIHostName("api.example");
        assertTrue(name.equals(lower));
        assertEquals(lower.hashCode(), name.hashCode());
        assertTrue(name.toString().contains("Api.Example"));
        SNIMatcher matcher = SNIHostName.createSNIMatcher("api[.]example");
        assertEquals(StandardConstants.SNI_HOST_NAME, matcher.getType());
        assertTrue(matcher.matches(name));
        assertFalse(matcher.matches(new SNIHostName("other.example")));
        assertThrows(IllegalArgumentException.class, () -> new SNIHostName(new byte[0]));
    }

    private static class Name extends SNIServerName {
        Name(int type, byte[] value) { super(type, value); }
    }

    @Test void opaqueServerNameCopiesInputAndOutput() {
        byte[] original = {1, 2};
        SNIServerName name = new Name(7, original);
        original[0] = 3;
        name.getEncoded()[1] = 4;
        assertArrayEquals(new byte[]{1, 2}, name.getEncoded());
        assertEquals(7, name.getType());
        assertTrue(name.toString().contains("01:02"));
        var same = new Name(7, new byte[]{1, 2});
        assertTrue(name.equals(same));
        assertEquals(same.hashCode(), name.hashCode());
        assertFalse(name.equals(new Name(8, new byte[]{1, 2})));
        assertThrows(IllegalArgumentException.class, () -> new Name(256, original));
    }

    @Test void sessionCacheConfigurationIsScopedToOneSide() throws Exception {
        var context = context();
        SSLSessionContext server = context.getServerSessionContext();
        SSLSessionContext client = context.getClientSessionContext();
        int original = server.getSessionTimeout();
        client.setSessionTimeout(37);
        client.setSessionCacheSize(4);
        assertThrows(IllegalArgumentException.class, () -> client.setSessionTimeout(-1));
        assertThrows(IllegalArgumentException.class, () -> client.setSessionCacheSize(-1));
        assertEquals(37, client.getSessionTimeout());
        assertEquals(4, client.getSessionCacheSize());
        assertEquals(original, server.getSessionTimeout());
        assertNull(client.getSession(new byte[]{1}));
        assertFalse(client.getIds().hasMoreElements());
    }

    @Test void replacingSessionValuesNotifiesBothListeners() throws Exception {
        SSLSession session = context().createSSLEngine().getSession();
        var events = new ArrayList<String>();
        class Listener implements SSLSessionBindingListener {
            final String id;
            Listener(String id) { this.id = id; }
            public void valueBound(SSLSessionBindingEvent event) {
                assertSame(session, event.getSession());
                events.add("+" + id + event.getName());
            }
            public void valueUnbound(SSLSessionBindingEvent event) {
                assertSame(session, event.getSession());
                events.add("-" + id + event.getName());
            }
        }
        session.putValue("key", new Listener("a"));
        session.putValue("key", new Listener("b"));
        session.removeValue("key");
        assertEquals(List.of("+akey", "-akey", "+bkey", "-bkey"), events);
        assertNull(session.getSessionContext());
        assertTrue(session.getLastAccessedTime() >= session.getCreationTime());
        assertThrows(IllegalArgumentException.class, () -> new SSLSessionBindingEvent(null, "key"));
    }

    @Test void unboundClientRetainsProtocolSelectorUntilCleared() throws Exception {
        var factory = context().getSocketFactory();
        try (var socket = (SSLSocket) factory.createSocket()) {
            assertFalse(socket.isConnected());
            assertNull(socket.getHandshakeSession());
            assertNull(socket.getHandshakeApplicationProtocol());
            assertNull(socket.getApplicationProtocol());
            socket.setUseClientMode(false);
            socket.setNeedClientAuth(true);
            assertTrue(socket.getNeedClientAuth());
            socket.setWantClientAuth(true);
            assertTrue(socket.getWantClientAuth());
            assertFalse(socket.getNeedClientAuth());
            var scheme = factory.getDefaultCipherSuites()[0];
            assertTrue(List.of(socket.getSupportedCipherSuites()).contains(scheme));
            socket.setEnabledCipherSuites(new String[]{scheme});
            assertArrayEquals(new String[]{scheme}, socket.getEnabledCipherSuites());
            assertTrue(List.of(socket.getSupportedProtocols()).contains("TLSv1.3"));
            BiFunction<SSLSocket, List<String>, String> select = (s, names) -> names.getFirst();
            socket.setHandshakeApplicationProtocolSelector(select);
            assertSame(select, socket.getHandshakeApplicationProtocolSelector());
            socket.setHandshakeApplicationProtocolSelector(null);
            assertNull(socket.getHandshakeApplicationProtocolSelector());
        }
    }

    @Test void serverConfigurationIsIndependentOfSiblingSocket() throws Exception {
        var factory = context().getServerSocketFactory();
        try (var server = (SSLServerSocket) factory.createServerSocket();
             var sibling = (SSLServerSocket) factory.createServerSocket()) {
            assertFalse(server.isBound());
            assertFalse(server.getUseClientMode());
            server.setWantClientAuth(true);
            assertFalse(server.getNeedClientAuth());
            assertTrue(server.getWantClientAuth());
            assertFalse(sibling.getWantClientAuth());
            String[] defaults = factory.getDefaultCipherSuites();
            assertArrayEquals(defaults, server.getEnabledCipherSuites());
            assertTrue(List.of(server.getSupportedCipherSuites()).containsAll(List.of(defaults)));
            server.setEnabledCipherSuites(new String[]{defaults[0]});
            assertArrayEquals(new String[]{defaults[0]}, server.getEnabledCipherSuites());
            assertArrayEquals(defaults, sibling.getEnabledCipherSuites());
            assertTrue(List.of(server.getSupportedProtocols()).containsAll(List.of(server.getEnabledProtocols())));
            server.setUseClientMode(true);
            assertTrue(server.getUseClientMode());
        }
    }
}
