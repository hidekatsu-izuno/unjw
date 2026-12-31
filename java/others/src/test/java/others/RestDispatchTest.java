// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.lang.annotation.Annotation;
import java.util.concurrent.TimeUnit;
import jakarta.ws.rs.*;
import jakarta.ws.rs.container.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.ext.*;
import org.glassfish.jersey.internal.MapPropertiesDelegate;
import org.glassfish.jersey.server.*;
import org.junit.jupiter.api.*;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import static org.junit.jupiter.api.Assertions.*;

@TestInstance(TestInstance.Lifecycle.PER_CLASS)
public class RestDispatchTest {
    private ApplicationHandler server;
    private static final URI ROOT = URI.create("http://localhost/");

    public static class Problem extends RuntimeException {}
    public static class Mapper implements ExceptionMapper<Problem> {
        public Response toResponse(Problem cause) {
            return Response.status(409).entity("conflict").type(MediaType.TEXT_PLAIN).build();
        }
    }

    private record State(boolean accepted, boolean suspended, boolean done, boolean cancelled, boolean repeated) {}

    public static class Disconnect implements ConnectionCallback {
        public void onDisconnect(AsyncResponse pending) { pending.cancel(); }
    }

    public static class Finished implements CompletionCallback {
        public void onComplete(Throwable failure) { assertNull(failure); }
    }

    @Path("async")
    public static class Jobs {
        @GET @Path("{action}") @Produces(MediaType.TEXT_PLAIN)
        public void dispatch(@PathParam("action") String action, @Suspended AsyncResponse pending,
                             @Context ContainerRequestContext context) {
            assertTrue(pending.isSuspended());
            assertFalse(pending.isDone());
            assertTrue(pending.setTimeout(30, TimeUnit.SECONDS));
            TimeoutHandler timeout = response -> response.resume("expired");
            pending.setTimeoutHandler(timeout);
            if (action.equals("timeout") || action.equals("disconnect")) {
                var registered = pending.register(Disconnect.class);
                assertTrue(registered.contains(ConnectionCallback.class));
                var classes = pending.register(Finished.class, Disconnect.class);
                assertTrue(classes.get(Finished.class).contains(CompletionCallback.class));
                assertTrue(classes.get(Disconnect.class).contains(ConnectionCallback.class));
                ConnectionCallback disconnect = new Disconnect();
                assertTrue(pending.register(disconnect).contains(ConnectionCallback.class));
                var done = new ArrayList<Throwable>();
                CompletionCallback completion = done::add;
                var callbacks = pending.register(completion, disconnect);
                assertTrue(callbacks.get(completion.getClass()).contains(CompletionCallback.class));
                context.setProperty("completions", done);
                // Deliver the event directly so no timeout or broken network connection is needed.
                if (action.equals("timeout")) timeout.handleTimeout(pending);
                else disconnect.onDisconnect(pending);
                context.setProperty("state", new State(true, pending.isSuspended(), pending.isDone(),
                        pending.isCancelled(), pending.resume("second")));
                return;
            }
            boolean accepted = switch (action) {
                case "ok" -> pending.resume("ready");
                case "error" -> pending.resume(new Problem());
                case "cancel" -> pending.cancel();
                case "delay" -> pending.cancel(12);
                case "date" -> pending.cancel(new Date(0));
                default -> throw new AssertionError(action);
            };
            context.setProperty("state", new State(accepted, pending.isSuspended(), pending.isDone(),
                    pending.isCancelled(), pending.resume("second")));
        }
    }

    @Path("text")
    public static class Text {
        @POST @Consumes(MediaType.TEXT_PLAIN) @Produces(MediaType.TEXT_PLAIN)
        public String echo(String body, @Context HttpHeaders headers, @Context Providers providers,
                           @Context ResourceContext resources) throws Exception {
            assertTrue(headers.containsHeaderString("X-Parts", ";", "two"::equals));
            var metadata = new Annotation[0];
            var plain = MediaType.TEXT_PLAIN_TYPE;
            var reader = providers.getMessageBodyReader(String.class, String.class, metadata, plain);
            var writer = providers.getMessageBodyWriter(String.class, String.class, metadata, plain);
            assertTrue(reader.isReadable(String.class, String.class, metadata, plain));
            assertTrue(writer.isWriteable(String.class, String.class, metadata, plain));
            assertNull(providers.getContextResolver(Text.class, plain));
            var mapper = providers.getExceptionMapper(Problem.class);
            try (Response error = mapper.toResponse(new Problem())) {
                assertEquals(409, error.getStatus());
            }
            assertNotNull(resources.getResource(Text.class));
            var helper = resources.initResource(new Helper());
            assertEquals("POST", helper.request.getMethod());
            var data = new ByteArrayInputStream(body.getBytes(StandardCharsets.UTF_8));
            return reader.readFrom(String.class, String.class, metadata, plain, headers.getRequestHeaders(), data);
        }
    }

    public static class Helper {
        @Context Request request;
    }

    public static class Transform implements ReaderInterceptor, WriterInterceptor {
        public Object aroundReadFrom(ReaderInterceptorContext context) throws IOException {
            String prefix = context.getHeaders().getFirst("X-Label");
            context.setProperty("prefix", prefix);
            return prefix + ":" + context.proceed();
        }

        private final WriterInterceptor labeled = context -> {
            verifyContext(context);
            context.setEntity(context.getEntity() + "!");
            context.getHeaders().putSingle("X-Processed", context.getProperty("prefix"));
            context.proceed();
        };

        public void aroundWriteTo(WriterInterceptorContext context) throws IOException {
            if (context.getProperty("prefix") == null) context.proceed();
            else labeled.aroundWriteTo(context);
        }

        private void verifyContext(InterceptorContext context) {
            assertTrue(context.getPropertyNames().contains("prefix"));
            assertEquals("text", context.getMediaType().getType());
            context.setType(String.class);
            context.setGenericType(String.class);
            context.setAnnotations(new Annotation[0]);
            assertEquals(String.class, context.getGenericType());
            assertEquals(0, context.getAnnotations().length);
        }
    }

    @BeforeAll void start() {
        ResourceConfig config = new ResourceConfig(Jobs.class, Mapper.class, Text.class);
        config.register(Transform.class, ReaderInterceptor.class, WriterInterceptor.class);
        server = new ApplicationHandler(config);
    }

    @AfterAll void stop() {
        if (server != null) server.onShutdown(null);
    }

    private record Result(int status, String retry, String body) {}

    private Result get(String action) throws Exception {
        var request = new ContainerRequest(ROOT, ROOT.resolve("async/" + action), "GET",
                null, new MapPropertiesDelegate(), server.getConfiguration());
        var bytes = new ByteArrayOutputStream();
        var response = server.apply(request, bytes).get(5, TimeUnit.SECONDS);
        var state = assertInstanceOf(State.class, request.getProperty("state"));
        assertEquals(new State(true, false, true, !Set.of("ok", "error", "timeout").contains(action), false), state);
        if (action.equals("timeout") || action.equals("disconnect"))
            assertEquals(Collections.singletonList(null), request.getProperty("completions"));
        return new Result(response.getStatus(), response.getHeaderString(HttpHeaders.RETRY_AFTER),
                bytes.toString(StandardCharsets.UTF_8));
    }

    @Test void timeoutResumesOnceAndDisconnectCancelsTheSuspendedRequest() throws Exception {
        var parameters = Jobs.class.getMethod("dispatch", String.class, AsyncResponse.class, ContainerRequestContext.class)
                .getParameters();
        InvocationEvidence.observed(Suspended.class, parameters[1].getAnnotation(Suspended.class));
        InvocationEvidence.observed(Context.class, parameters[2].getAnnotation(Context.class));
        assertEquals(new Result(200, null, "expired"), get("timeout"));
        assertEquals(503, get("disconnect").status());
    }

    @Test void resumedEntityIsWrittenOnce() throws Exception {
        assertEquals(new Result(200, null, "ready"), get("ok"));
    }

    @Test void resumedExceptionUsesRegisteredMapper() throws Exception {
        assertEquals(new Result(409, null, "conflict"), get("error"));
    }

    @ParameterizedTest @ValueSource(strings = {"cancel", "delay", "date"})
    void cancellationReturnsServiceUnavailableWithRequestedRetry(String mode) throws Exception {
        var result = get(mode);
        assertEquals(503, result.status);
        switch (mode) {
            case "cancel" -> assertNull(result.retry);
            case "delay" -> assertEquals("12", result.retry);
            case "date" -> assertEquals("Thu, 01 Jan 1970 00:00:00 GMT", result.retry);
        }
    }

    @Test void requestAndResponseInterceptorsShareProperties() throws Exception {
        var request = new ContainerRequest(ROOT, ROOT.resolve("text"), "POST", null,
                new MapPropertiesDelegate(), server.getConfiguration());
        request.getHeaders().putSingle("Content-Type", "text/plain;charset=UTF-8");
        request.getHeaders().putSingle("X-Label", "sample");
        request.getHeaders().putSingle("X-Parts", "one;two");
        request.setEntityStream(new ByteArrayInputStream("日本".getBytes(StandardCharsets.UTF_8)));
        var output = new ByteArrayOutputStream();
        var response = server.apply(request, output).get(5, TimeUnit.SECONDS);
        assertEquals(200, response.getStatus());
        assertEquals("sample", response.getHeaderString("X-Processed"));
        assertEquals("sample:日本!", output.toString(StandardCharsets.UTF_8));
    }
}
