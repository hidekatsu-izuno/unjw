// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.ws.rs.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.ext.RuntimeDelegate;
import java.io.ByteArrayOutputStream;
import java.net.URI;
import java.util.*;
import java.util.concurrent.*;
import org.glassfish.jersey.internal.MapPropertiesDelegate;
import org.glassfish.jersey.server.ApplicationHandler;
import org.glassfish.jersey.server.ContainerRequest;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.parallel.Isolated;
import static org.junit.jupiter.api.Assertions.*;

@Isolated
public class RestBootstrapTest {
    @Path("status")
    public static class Status {
        @GET @Produces(MediaType.TEXT_PLAIN)
        public String status() { return "online"; }
    }

    public static class Service extends Application {
        public Set<Class<?>> getClasses() { return Set.of(Status.class); }
    }

    record Stopped(Application application) implements SeBootstrap.Instance.StopResult {
        public <T> T unwrap(Class<T> type) { return type.cast(application); }
    }

    static class Running implements SeBootstrap.Instance {
        final Application application;
        final ApplicationHandler handler;
        final SeBootstrap.Configuration settings;
        final CompletableFuture<StopResult> result = new CompletableFuture<>();
        Running(Application application, SeBootstrap.Configuration settings) {
            this.application = application;
            this.settings = settings;
            handler = new ApplicationHandler(application);
        }
        public SeBootstrap.Configuration configuration() { return settings; }
        public <T> T unwrap(Class<T> type) { return type.cast(handler); }
        public synchronized CompletionStage<StopResult> stop() {
            if (!result.isDone()) {
                handler.onShutdown(null);
                result.complete(new Stopped(application));
            }
            return result;
        }
    }

    // Route both bootstrap overloads to Jersey without opening a listening socket.
    static class Local extends RuntimeDelegate {
        final RuntimeDelegate provider;
        Local(RuntimeDelegate provider) { super(); this.provider = provider; }
        public UriBuilder createUriBuilder() { return provider.createUriBuilder(); }
        public Response.ResponseBuilder createResponseBuilder() { return provider.createResponseBuilder(); }
        public Variant.VariantListBuilder createVariantListBuilder() { return provider.createVariantListBuilder(); }
        public Link.Builder createLinkBuilder() { return provider.createLinkBuilder(); }
        public <T> HeaderDelegate<T> createHeaderDelegate(Class<T> type) { return provider.createHeaderDelegate(type); }
        public EntityPart.Builder createEntityPartBuilder(String name) { return provider.createEntityPartBuilder(name); }
        public SeBootstrap.Configuration.Builder createConfigurationBuilder() {
            return new SeBootstrap.Configuration.Builder() {
                final Map<String, Object> values = new HashMap<>();
                public SeBootstrap.Configuration.Builder property(String name, Object value) {
                    values.put(name, value);
                    return this;
                }
                public <T> SeBootstrap.Configuration.Builder from(
                        java.util.function.BiFunction<String, Class<T>, Optional<T>> source) {
                    throw new UnsupportedOperationException();
                }
                public SeBootstrap.Configuration build() {
                    assertSame(Local.this, RuntimeDelegate.getInstance());
                    return Map.copyOf(values)::get;
                }
            };
        }
        public <T> T createEndpoint(Application application, Class<T> type) {
            if (type != ApplicationHandler.class) throw new UnsupportedOperationException();
            return type.cast(new ApplicationHandler(application));
        }
        public CompletionStage<SeBootstrap.Instance> bootstrap(Application app, SeBootstrap.Configuration config) {
            InvocationEvidence.callback();
            return CompletableFuture.completedFuture(new Running(app, config));
        }
        public CompletionStage<SeBootstrap.Instance> bootstrap(Class<? extends Application> type,
                                                               SeBootstrap.Configuration config) {
            InvocationEvidence.callback();
            try {
                return CompletableFuture.completedFuture(new Running(type.getConstructor().newInstance(), config));
            } catch (ReflectiveOperationException error) {
                return CompletableFuture.failedFuture(error);
            }
        }
    }

    private void checkRoute(ApplicationHandler handler) throws Exception {
        var base = URI.create("http://localhost/");
        var request = new ContainerRequest(base, base.resolve("status"), "GET", null,
                new MapPropertiesDelegate(), handler.getConfiguration());
        var bytes = new ByteArrayOutputStream();
        assertEquals(200, handler.apply(request, bytes).get(5, TimeUnit.SECONDS).getStatus());
        assertEquals("online", bytes.toString());
    }

    @Test void applicationAndClassOverloadsStartAndStopSeparateJerseyHandlers() throws Exception {
        RuntimeDelegate previous = RuntimeDelegate.getInstance();
        RuntimeDelegate local = new Local(previous);
        RuntimeDelegate.setInstance(local);
        try {
            var service = new Service();
            var settings = local.createConfigurationBuilder().property("scope", "test").build();
            assertEquals("test", settings.property("scope"));
            assertThrows(UnsupportedOperationException.class, () -> local.createEndpoint(service, String.class));
            var direct = local.createEndpoint(service, ApplicationHandler.class);
            try { checkRoute(direct); }
            finally { direct.onShutdown(null); }
            // Jersey initialization may install its own RuntimeDelegate. Restore the local handler before each start.
            RuntimeDelegate.setInstance(local);
            assertSame(local, RuntimeDelegate.getInstance());
            var first = SeBootstrap.start(service).toCompletableFuture().get(5, TimeUnit.SECONDS);
            try {
                assertNotNull(first.configuration());
                checkRoute(first.unwrap(ApplicationHandler.class));
            } finally {
                first.stop().toCompletableFuture().join();
            }
            var stopped = first.stop().toCompletableFuture().join();
            assertSame(service, stopped.unwrap(Application.class));
            RuntimeDelegate.setInstance(local);
            assertSame(local, RuntimeDelegate.getInstance());
            var second = SeBootstrap.start(Service.class).toCompletableFuture().get(5, TimeUnit.SECONDS);
            try {
                checkRoute(second.unwrap(ApplicationHandler.class));
            } finally {
                var result = second.stop().toCompletableFuture().join();
                assertNotSame(service, result.unwrap(Service.class));
            }
        } finally {
            RuntimeDelegate.setInstance(previous);
        }
    }
}
