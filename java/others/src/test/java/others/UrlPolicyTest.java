// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.*;
import java.net.Authenticator.RequestorType;
import java.security.Principal;
import java.security.cert.Certificate;
import java.util.*;
import javax.net.ssl.SSLPeerUnverifiedException;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class UrlPolicyTest {
    static final URI RESOURCE = URI.create("https://cache.invalid/doc");

    static class Decline extends Authenticator {
        final List<String> calls = new ArrayList<>();
        Decline() { super(); }
        protected PasswordAuthentication getPasswordAuthentication() {
            calls.add(getRequestorType() + ":" + getRequestingPort() + ":" + getRequestingURL());
            return super.getPasswordAuthentication();
        }
    }

    @Test void explicitAndDefaultCallbacksReceiveSeparateRequestContexts() throws Exception {
        var installed = new Decline();
        var explicit = new Decline();
        var previous = Authenticator.getDefault();
        var local = InetAddress.getLoopbackAddress();
        var url = RESOURCE.toURL();
        try {
            Authenticator.setDefault(installed);
            assertNull(Authenticator.requestPasswordAuthentication(local, 80, "http", "test", "basic"));
            assertNull(Authenticator.requestPasswordAuthentication("local", local, 8080, "http", "test",
                    "basic", url, RequestorType.PROXY));
            assertNull(Authenticator.requestPasswordAuthentication(explicit, "local", local, 443, "https",
                    "test", "basic", url, RequestorType.SERVER));
            assertNull(explicit.requestPasswordAuthenticationInstance("local", local, 81, "http", "test",
                    "basic", null, RequestorType.PROXY));
        } finally {
            Authenticator.setDefault(previous);
        }
        assertEquals(List.of("SERVER:80:null", "PROXY:8080:" + url), installed.calls);
        assertEquals(List.of("SERVER:443:" + url, "PROXY:81:null"), explicit.calls);
    }

    static class Routes extends ProxySelector {
        final Proxy proxy = new Proxy(Proxy.Type.HTTP, InetSocketAddress.createUnresolved("proxy.invalid", 8000));
        boolean failed;
        Routes() { super(); }
        public List<Proxy> select(URI uri) { return List.of(failed ? Proxy.NO_PROXY : proxy); }
        public void connectFailed(URI uri, SocketAddress address, IOException failure) {
            failed = proxy.address().equals(address);
        }
    }

    static class Cookies extends CookieHandler {
        final CookieManager manager = new CookieManager();
        Cookies() { super(); }
        public void put(URI uri, Map<String, List<String>> headers) throws IOException { manager.put(uri, headers); }
        public Map<String, List<String>> get(URI uri, Map<String, List<String>> headers) throws IOException {
            return manager.get(uri, headers);
        }
    }

    @Test void fallbackToDirectRouteKeepsCookiePathRestrictions() throws Exception {
        ProxySelector routes = new Routes();
        var proxy = routes.select(RESOURCE).getFirst();
        assertEquals(Proxy.Type.HTTP, proxy.type());
        CookieHandler cookies = new Cookies();
        cookies.put(RESOURCE, Map.of("Set-Cookie", List.of("choice=blue; Path=/doc")));
        routes.connectFailed(RESOURCE, proxy.address(), new IOException("offline"));
        assertEquals(List.of(Proxy.NO_PROXY), routes.select(RESOURCE));
        assertEquals(List.of("choice=blue"), cookies.get(RESOURCE, Map.of()).get("Cookie"));
        assertTrue(cookies.get(RESOURCE.resolve("/other"), Map.of()).get("Cookie").isEmpty());
    }

    static class Entry extends CacheResponse {
        final byte[] data;
        Entry(byte[] data) { super(); this.data = data; }
        public Map<String, List<String>> getHeaders() { return Map.of("Content-Length", List.of("" + data.length)); }
        public InputStream getBody() { return new ByteArrayInputStream(data); }
    }

    static class Cache extends ResponseCache {
        final Map<URI, Entry> entries = new HashMap<>();
        Cache() { super(); }
        public CacheResponse get(URI uri, String method, Map<String, List<String>> headers) {
            return "GET".equals(method) ? entries.get(uri) : null;
        }
        public CacheRequest put(URI uri, URLConnection connection) { return new Pending(uri); }

        class Pending extends CacheRequest {
            boolean aborted;
            Pending(URI uri) {
                super();
                body = new ByteArrayOutputStream() {
                    public void close() {
                        if (!aborted) entries.put(uri, new Entry(toByteArray()));
                    }
                };
            }
            final OutputStream body;
            public OutputStream getBody() { return body; }
            public void abort() { aborted = true; }
        }
    }

    @Test void partialReplacementDoesNotExposeOrOverwritePreviousBody() throws Exception {
        ResponseCache cache = new Cache();
        var request = cache.put(RESOURCE, null);
        try (var body = request.getBody()) {
            body.write(new byte[]{3, 4});
            assertNull(cache.get(RESOURCE, "GET", Map.of()));
        }
        var update = cache.put(RESOURCE, null);
        try (var body = update.getBody()) {
            body.write(5);
            update.abort();
        }
        var entry = cache.get(RESOURCE, "GET", Map.of());
        assertEquals(List.of("2"), entry.getHeaders().get("Content-Length"));
        assertArrayEquals(new byte[]{3, 4}, entry.getBody().readAllBytes());
        assertNull(cache.get(RESOURCE, "POST", Map.of()));
    }

    static class AnonymousEntry extends SecureCacheResponse {
        AnonymousEntry() { super(); }
        public String getCipherSuite() { return "SSL_NULL_WITH_NULL_NULL"; }
        public List<Certificate> getLocalCertificateChain() { return null; }
        public Principal getLocalPrincipal() { return null; }
        public List<Certificate> getServerCertificateChain() throws SSLPeerUnverifiedException {
            throw new SSLPeerUnverifiedException("no peer");
        }
        public Principal getPeerPrincipal() throws SSLPeerUnverifiedException {
            throw new SSLPeerUnverifiedException("no peer");
        }
        public InputStream getBody() { return InputStream.nullInputStream(); }
        public Map<String, List<String>> getHeaders() { return Map.of(); }
    }

    @Test void anonymousResponseDistinguishesAbsentLocalIdentityFromUnverifiedPeer() throws Exception {
        SecureCacheResponse response = new AnonymousEntry();
        assertNull(response.getLocalCertificateChain());
        assertNull(response.getLocalPrincipal());
        assertThrows(SSLPeerUnverifiedException.class, response::getServerCertificateChain);
        assertThrows(SSLPeerUnverifiedException.class, response::getPeerPrincipal);
        assertTrue(response.getSSLSession().isEmpty());
    }
}
