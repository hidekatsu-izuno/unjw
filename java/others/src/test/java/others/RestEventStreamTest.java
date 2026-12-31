// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.ws.rs.client.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.sse.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.concurrent.*;
import org.glassfish.jersey.media.sse.EventInput;
import org.glassfish.jersey.media.sse.SseFeature;
import org.glassfish.jersey.server.ApplicationHandler;
import org.glassfish.jersey.server.ResourceConfig;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class RestEventStreamTest {
    @Test void readMultipleEventsWithExplicitAndInferredMediaTypes() {
        var data = "id: 12\ndata: one\ndata: two\n\ndata: three\n\ndata: four\n\n";
        try (var client = ClientBuilder.newClient()) {
            client.register(SseFeature.class);
            client.register((ClientRequestFilter) request -> request.abortWith(Response.ok(
                    new ByteArrayInputStream(data.getBytes(StandardCharsets.UTF_8)),
                    MediaType.SERVER_SENT_EVENTS_TYPE).build()));
            try (EventInput input = client.target("http://localhost/feed").request()
                    .accept(MediaType.SERVER_SENT_EVENTS_TYPE).get(EventInput.class)) {
                GenericType<String> type = new GenericType<>() {};
                InboundSseEvent first = input.read();
                assertEquals("12", first.getId());
                assertEquals("one\ntwo", first.readData(type));
                InboundSseEvent second = input.read();
                assertEquals("three", second.readData(type, MediaType.TEXT_PLAIN_TYPE));
                InboundSseEvent third = input.read();
                assertEquals("four", third.readData(String.class, MediaType.TEXT_PLAIN_TYPE));
                assertNull(input.read());
            }
        }
    }

    private static class Sink implements SseEventSink {
        final CompletableFuture<Void> closed = new CompletableFuture<>();
        final CompletableFuture<OutboundSseEvent> delivered = new CompletableFuture<>();
        public void close() { closed.complete(null); }
        public boolean isClosed() { return closed.isDone(); }
        public CompletionStage<?> send(OutboundSseEvent event) {
            delivered.complete(event);
            return CompletableFuture.completedFuture(null);
        }
    }

    @Test void broadcasterCanLeaveRegisteredSinksOpen() throws Exception {
        var server = new ApplicationHandler(new ResourceConfig().register(SseFeature.class));
        try {
            checkBroadcaster(server.getInjectionManager().getInstance(Sse.class));
        } finally {
            server.onShutdown(null);
        }
    }

    private void checkBroadcaster(Sse sse) throws Exception {
        for (boolean cascade : List.of(false, true)) {
            var sink = new Sink();
            var broadcaster = sse.newBroadcaster();
            broadcaster.register(sink);
            var event = sse.newEventBuilder().mediaType(MediaType.TEXT_PLAIN_TYPE).data("hello").build();
            broadcaster.broadcast(event).toCompletableFuture().get(5, TimeUnit.SECONDS);
            // Jersey may finish publishing before the subscriber has processed the event.
            var message = sink.delivered.get(5, TimeUnit.SECONDS);
            assertEquals(MediaType.TEXT_PLAIN_TYPE, message.getMediaType());
            assertEquals("hello", message.getData());
            broadcaster.close(cascade);
            if (cascade) sink.closed.get(5, TimeUnit.SECONDS);
            assertEquals(cascade, sink.isClosed());
            sink.close();
        }
    }
}
