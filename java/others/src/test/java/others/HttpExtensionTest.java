// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.*;
import java.net.http.*;
import java.net.http.HttpResponse.*;
import java.nio.ByteBuffer;
import java.time.Duration;
import java.util.*;
import java.util.concurrent.*;
import javax.net.ssl.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class HttpExtensionTest {
    static class Request extends HttpRequest {
        final URI address;
        Request(URI address) { super(); this.address = address; }
        public URI uri() { return address; }
        public String method() { return "GET"; }
        public HttpHeaders headers() { return HttpHeaders.of(Map.of(), (name, value) -> true); }
        public Optional<Duration> timeout() { return Optional.empty(); }
        public boolean expectContinue() { return false; }
        public Optional<BodyPublisher> bodyPublisher() { return Optional.empty(); }
        public Optional<HttpClient.Version> version() { return Optional.empty(); }
    }

    record Refusal(HttpRequest request) implements HttpResponse<Void> {
        public int statusCode() { return 403; }
        public URI uri() { return request.uri(); }
        public HttpHeaders headers() { return request.headers(); }
        public HttpClient.Version version() { return HttpClient.Version.HTTP_1_1; }
        public Optional<SSLSession> sslSession() { return Optional.empty(); }
        public Optional<HttpResponse<Void>> previousResponse() { return Optional.empty(); }
        public Void body() { return null; }
    }

    @Test void rejectedUpgradePreservesResponseAndRequestIdentity() throws Exception {
        URI uri = URI.create("http://unit.invalid/events");
        HttpRequest request = new Request(uri);
        var built = HttpRequest.newBuilder(uri).GET().build();
        assertEquals(request, built);
        assertEquals(built.hashCode(), request.hashCode());
        assertNotEquals(request, HttpRequest.newBuilder(uri).header("Accept", "text/plain").build());
        HttpResponse<Void> response = new Refusal(request);
        assertTrue(response.connectionLabel().isEmpty());
        var error = new WebSocketHandshakeException(response);
        assertSame(response, error.getResponse());
        assertSame(request, error.getResponse().request());
        assertEquals(403, error.getResponse().statusCode());
        assertNull(new WebSocketHandshakeException(null).getResponse());
        var bytes = new ByteArrayOutputStream();
        error.initCause(new IOException("upgrade declined"));
        try (var out = new ObjectOutputStream(bytes)) { out.writeObject(error); }
        try (var in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            var restored = (WebSocketHandshakeException) in.readObject();
            assertNull(restored.getResponse());
            assertEquals("upgrade declined", restored.getCause().getMessage());
        }
    }

    static class Offline extends HttpClient {
        int shutdowns;
        Offline() { super(); }
        public Optional<CookieHandler> cookieHandler() { return Optional.empty(); }
        public Optional<Duration> connectTimeout() { return Optional.empty(); }
        public Redirect followRedirects() { return Redirect.NEVER; }
        public Optional<ProxySelector> proxy() { return Optional.empty(); }
        public SSLContext sslContext() { throw new UnsupportedOperationException(); }
        public SSLParameters sslParameters() { return new SSLParameters(); }
        public Optional<Authenticator> authenticator() { return Optional.empty(); }
        public Version version() { return Version.HTTP_1_1; }
        public Optional<Executor> executor() { return Optional.empty(); }
        public <T> HttpResponse<T> send(HttpRequest request, BodyHandler<T> handler) throws IOException {
            throw new IOException("offline");
        }
        public <T> CompletableFuture<HttpResponse<T>> sendAsync(HttpRequest request, BodyHandler<T> handler) {
            return CompletableFuture.failedFuture(new IOException("offline"));
        }
        public <T> CompletableFuture<HttpResponse<T>> sendAsync(HttpRequest request, BodyHandler<T> handler,
                                                               PushPromiseHandler<T> push) {
            return sendAsync(request, handler);
        }
        public void shutdown() { shutdowns++; }
    }

    @Test void inheritedLifecycleDelegatesToShutdownAndRejectsUnsupportedWebSocket() throws Exception {
        var client = new Offline();
        assertThrows(UnsupportedOperationException.class, client::newWebSocketBuilder);
        assertThrows(NullPointerException.class, () -> client.awaitTermination(null));
        client.shutdownNow();
        assertEquals(1, client.shutdowns);
        client.close();
        assertEquals(2, client.shutdowns);
        assertTrue(client.awaitTermination(Duration.ZERO));
    }

    static class Frames implements WebSocket {
        long demand;
        byte[] lastPong;
        public void request(long n) { demand += n; }
        public CompletableFuture<WebSocket> sendPong(ByteBuffer payload) {
            lastPong = new byte[payload.remaining()];
            payload.get(lastPong);
            return CompletableFuture.completedFuture(this);
        }
        public CompletableFuture<WebSocket> sendText(CharSequence data, boolean last) { throw new UnsupportedOperationException(); }
        public CompletableFuture<WebSocket> sendBinary(ByteBuffer data, boolean last) { throw new UnsupportedOperationException(); }
        public CompletableFuture<WebSocket> sendPing(ByteBuffer data) { throw new UnsupportedOperationException(); }
        public CompletableFuture<WebSocket> sendClose(int status, String reason) { throw new UnsupportedOperationException(); }
        public String getSubprotocol() { return ""; }
        public boolean isInputClosed() { return false; }
        public boolean isOutputClosed() { return false; }
        public void abort() { throw new UnsupportedOperationException(); }
    }

    @Test void defaultListenerRequestsOneMoreFrameUntilTerminalEvents() {
        var frames = new Frames();
        WebSocket socket = frames;
        WebSocket.Listener listener = new WebSocket.Listener() {};
        listener.onOpen(socket);
        assertEquals(1, frames.demand);
        assertNull(listener.onText(socket, "part", false));
        assertEquals(2, frames.demand);
        assertNull(listener.onBinary(socket, ByteBuffer.allocate(0), true));
        assertEquals(3, frames.demand);
        var payload = ByteBuffer.wrap(new byte[]{0, 1, 2}, 1, 2);
        assertNull(listener.onPing(socket, payload));
        assertEquals(4, frames.demand);
        assertSame(socket, socket.sendPong(payload).join());
        assertArrayEquals(new byte[]{1, 2}, frames.lastPong);
        assertNull(listener.onPong(socket, ByteBuffer.wrap(frames.lastPong)));
        assertEquals(5, frames.demand);
        assertNull(listener.onClose(socket, WebSocket.NORMAL_CLOSURE, "done"));
        listener.onError(socket, new IOException("closed"));
        assertEquals(5, frames.demand);
    }
}
