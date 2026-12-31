// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class UrlDispatchTest {
    static class Memory extends URLStreamHandler {
        Memory() { super(); }
        protected URLConnection openConnection(URL url) {
            InvocationEvidence.callback();
            return new URLConnection(url) {
                public void connect() { connected = true; }
                public InputStream getInputStream() {
                    connect();
                    return new ByteArrayInputStream(new byte[]{4, 5, 6});
                }
            };
        }
        void verify(URL first, URL second) throws IOException {
            assertEquals(-1, super.getDefaultPort());
            assertTrue(super.getHostAddress(first).isLoopbackAddress());
            assertTrue(super.hostsEqual(first, second));
            assertThrows(UnsupportedOperationException.class, () -> super.openConnection(first, Proxy.NO_PROXY));
        }
    }

    static class Length extends ContentHandler {
        Length() { super(); }
        public Object getContent(URLConnection connection) throws IOException {
            try (var in = connection.getInputStream()) { return in.readAllBytes().length; }
        }
    }

    static class MemoryProvider extends java.net.spi.URLStreamHandlerProvider {
        MemoryProvider() { super(); }
        public URLStreamHandler createURLStreamHandler(String protocol) {
            return protocol.equals("memory") ? new Memory() : null;
        }
    }

    @Test void protocolAndContentFactoriesChooseHandlersByType() throws Exception {
        URLStreamHandlerFactory protocols = new MemoryProvider();
        ContentHandlerFactory types = type -> type.equals("application/octet-stream") ? new Length() : null;
        assertNull(protocols.createURLStreamHandler("other"));
        assertNull(types.createContentHandler("text/plain"));
        URLStreamHandler handler = protocols.createURLStreamHandler("memory");
        var first = URL.of(URI.create("memory://127.0.0.1/data"), handler);
        var second = URL.of(URI.create("memory://127.0.0.1/other"), handler);
        assertInstanceOf(Memory.class, handler).verify(first, second);
        assertFalse(first.sameFile(second));
        var connection = first.openConnection();
        ContentHandler decoder = types.createContentHandler("application/octet-stream");
        assertEquals(3, decoder.getContent(connection));
        assertEquals(3, decoder.getContent(connection, new Class<?>[]{String.class, Number.class}));
        assertNull(decoder.getContent(connection, new Class<?>[]{String.class}));
    }

    @Test void permissionUsesExplicitDestinationWithoutOpeningTransport() throws Exception {
        var url = URI.create("http://127.0.0.1:8123/doc").toURL();
        var connection = (HttpURLConnection) url.openConnection(Proxy.NO_PROXY);
        try {
            assertEquals(new SocketPermission("127.0.0.1:8123", "connect"), connection.getPermission());
        } finally {
            connection.disconnect();
        }
    }
}
