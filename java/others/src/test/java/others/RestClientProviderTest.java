// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.ws.rs.client.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.sse.SseEventSource;
import java.net.*;
import java.nio.file.*;
import java.security.KeyStore;
import java.util.*;
import java.util.concurrent.*;
import javax.net.ssl.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

public class RestClientProviderTest {
    static class LocalClient extends ClientBuilder {
        final ClientBuilder builder = ClientBuilder.newBuilder();
        LocalClient() { super(); }
        public Client build() { return builder.build(); }
        public Configuration getConfiguration() { return builder.getConfiguration(); }
        public ClientBuilder property(String key, Object value) { builder.property(key, value); return this; }
        public ClientBuilder withConfig(Configuration c) { builder.withConfig(c); return this; }
        public ClientBuilder sslContext(SSLContext c) { builder.sslContext(c); return this; }
        public ClientBuilder keyStore(KeyStore k, char[] p) { builder.keyStore(k, p); return this; }
        public ClientBuilder trustStore(KeyStore store) { builder.trustStore(store); return this; }
        public ClientBuilder hostnameVerifier(HostnameVerifier v) { builder.hostnameVerifier(v); return this; }
        public ClientBuilder executorService(ExecutorService e) { builder.executorService(e); return this; }
        public ClientBuilder scheduledExecutorService(ScheduledExecutorService e) {
            builder.scheduledExecutorService(e);
            return this;
        }
        public ClientBuilder connectTimeout(long n, TimeUnit unit) { builder.connectTimeout(n, unit); return this; }
        public ClientBuilder readTimeout(long n, TimeUnit unit) { builder.readTimeout(n, unit); return this; }
        public ClientBuilder register(Class<?> c) { builder.register(c); return this; }
        public ClientBuilder register(Class<?> c, int p) { builder.register(c, p); return this; }
        public ClientBuilder register(Class<?> c, Class<?>... types) { builder.register(c, types); return this; }
        public ClientBuilder register(Class<?> c, Map<Class<?>, Integer> map) { builder.register(c, map); return this; }
        public ClientBuilder register(Object o) { builder.register(o); return this; }
        public ClientBuilder register(Object o, int p) { builder.register(o, p); return this; }
        public ClientBuilder register(Object o, Class<?>... types) { builder.register(o, types); return this; }
        public ClientBuilder register(Object o, Map<Class<?>, Integer> map) { builder.register(o, map); return this; }
    }

    static class Async implements RxInvokerProvider<CompletionStageRxInvoker> {
        public boolean isProviderFor(Class<?> type) { return type == CompletionStageRxInvoker.class; }
        public CompletionStageRxInvoker getRxInvoker(SyncInvoker invoker, ExecutorService executor) {
            return ((Invocation.Builder) invoker).rx();
        }
    }

    @Test void asynchronousInvocationUsesTheConfiguredRequestFilter() throws Exception {
        var builder = new LocalClient();
        builder.register((ClientRequestFilter) request -> request.abortWith(
                Response.ok(request.getUri().getRawPath(), MediaType.TEXT_PLAIN_TYPE).build()));
        try (var client = builder.build()) {
            RxInvokerProvider<CompletionStageRxInvoker> provider = new Async();
            assertFalse(provider.isProviderFor(SyncInvoker.class));
            assertTrue(provider.isProviderFor(CompletionStageRxInvoker.class));
            var request = client.target("http://example.invalid/catalog").path("first name").request();
            var invoker = provider.getRxInvoker(request, null);
            try (var reply = invoker.get().toCompletableFuture().get(5, TimeUnit.SECONDS)) {
                assertEquals(200, reply.getStatus());
                assertEquals("/catalog/first%20name", reply.readEntity(String.class));
            }
        }
    }

    public static class Feed extends SseEventSource.Builder {
        WebTarget target;
        long milliseconds;
        public Feed() { super(); }
        protected SseEventSource.Builder target(WebTarget target) {
            InvocationEvidence.callback();
            this.target = Objects.requireNonNull(target);
            return this;
        }
        public SseEventSource.Builder reconnectingEvery(long delay, TimeUnit unit) {
            milliseconds = unit.toMillis(delay);
            return this;
        }
        public SseEventSource build() {
            return SseEventSource.target(target).reconnectingEvery(milliseconds, TimeUnit.MILLISECONDS).build();
        }
    }

    @Test void eventSourceBuilderReceivesTargetBeforeTheConnectionIsOpened(@TempDir Path dir) throws Exception {
        String service = "META-INF/services/" + SseEventSource.Builder.class.getName();
        Files.createDirectories(dir.resolve(service).getParent());
        Files.writeString(dir.resolve(service), Feed.class.getName());
        var thread = Thread.currentThread();
        var previous = thread.getContextClassLoader();
        try (var client = new LocalClient().build();
             var loader = new URLClassLoader(new URL[]{dir.toUri().toURL()}, previous) {
                 public Enumeration<URL> getResources(String name) throws java.io.IOException {
                     return name.equals(service) ? findResources(name) : super.getResources(name);
                 }
             }) {
            var target = client.target("http://example.invalid/feed");
            Feed selected;
            try {
                thread.setContextClassLoader(loader);
                selected = assertInstanceOf(Feed.class, SseEventSource.target(target));
            } finally {
                thread.setContextClassLoader(previous);
            }
            assertSame(target, selected.target);
            try (var source = selected.reconnectingEvery(2, TimeUnit.SECONDS).build()) {
                assertEquals(2000, selected.milliseconds);
                assertFalse(source.isOpen());
            }
        }
    }
}
