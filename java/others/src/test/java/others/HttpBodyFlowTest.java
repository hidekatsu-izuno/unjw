// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.IOException;
import java.net.URI;
import java.net.http.*;
import java.net.http.HttpResponse.*;
import java.nio.ByteBuffer;
import java.time.Duration;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.Flow.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class HttpBodyFlowTest {
    private static final ResponseInfo OK = new ResponseInfo() {
        public int statusCode() { return 200; }
        public HttpClient.Version version() { return HttpClient.Version.HTTP_2; }
        public HttpHeaders headers() { return HttpHeaders.of(Map.of(), (k, v) -> true); }
    };

    private static final class Demand implements Subscription {
        long requested;
        boolean cancelled;
        public void request(long amount) { requested = amount; }
        public void cancel() { cancelled = true; }
    }

    private static class Count implements Subscriber<List<ByteBuffer>> {
        int bytes;
        boolean done;
        Throwable failure;
        public void onSubscribe(Subscription subscription) { subscription.request(2); }
        public void onNext(List<ByteBuffer> batch) { batch.forEach(buffer -> bytes += buffer.remaining()); }
        public void onComplete() { done = true; }
        public void onError(Throwable error) { failure = error; }
    }

    @Test void subscriberAdaptersApplyFinisherOnlyAfterCompletion() throws Exception {
        for (boolean handler : List.of(true, false)) {
            Count count = new Count();
            BodySubscriber<Integer> subscriber = handler
                    ? BodyHandlers.fromSubscriber(count, value -> value.bytes).apply(OK)
                    : BodySubscribers.fromSubscriber(count, value -> value.bytes);
            var result = subscriber.getBody().toCompletableFuture();
            var demand = new Demand();
            subscriber.onSubscribe(demand);
            assertEquals(2, demand.requested);
            subscriber.onNext(List.of(ByteBuffer.allocate(4).position(1), ByteBuffer.allocate(2)));
            assertFalse(result.isDone());
            subscriber.onComplete();
            assertEquals(5, result.get(1, TimeUnit.SECONDS));
            assertTrue(count.done);
            assertFalse(demand.cancelled);
        }
    }

    @Test void failedTransferCompletesAdapterAndSubscriberWithSameCause() {
        Count count = new Count();
        var subscriber = BodySubscribers.fromSubscriber(count);
        subscriber.onSubscribe(new Demand());
        var cause = new IOException("short body");
        subscriber.onError(cause);
        var result = subscriber.getBody().toCompletableFuture();
        assertSame(cause, assertThrows(CompletionException.class, result::join).getCause());
        assertSame(cause, count.failure);
        assertFalse(count.done);
    }

    @Test void replacementConsumesPayloadBeforeReturningTheSuppliedObject() {
        var token = new Object();
        for (var subscriber : List.of(BodySubscribers.replacing(token), BodyHandlers.replacing(token).apply(OK))) {
            var demand = new Demand();
            subscriber.onSubscribe(demand);
            assertTrue(demand.requested > 0);
            var result = subscriber.getBody().toCompletableFuture();
            subscriber.onNext(List.of(ByteBuffer.wrap(new byte[]{1, 2, 3})));
            assertFalse(result.isDone());
            subscriber.onComplete();
            assertSame(token, result.join());
        }
    }

    @Test void adaptingPublisherWithoutLengthPreservesSubscriptionAndBytes() {
        var original = HttpRequest.BodyPublishers.ofByteArray(new byte[]{42, 43});
        var body = HttpRequest.BodyPublishers.fromPublisher(original);
        assertEquals(-1, body.contentLength());
        var received = new ArrayList<Byte>();
        var complete = new CompletableFuture<Void>();
        body.subscribe(new Subscriber<>() {
            public void onSubscribe(Subscription subscription) { subscription.request(Long.MAX_VALUE); }
            public void onNext(ByteBuffer buffer) {
                while (buffer.hasRemaining()) received.add(buffer.get());
            }
            public void onError(Throwable failure) { complete.completeExceptionally(failure); }
            public void onComplete() { complete.complete(null); }
        });
        complete.orTimeout(1, TimeUnit.SECONDS).join();
        assertEquals(List.of((byte) 42, (byte) 43), received);
    }

    @Test void requestCopiesAndBuilderLimitsCanBeCheckedOffline() {
        var request = HttpRequest.newBuilder(URI.create("https://example.invalid/"))
                .header("X-Label", "value").build();
        var copy = HttpRequest.newBuilder(request, (k, v) -> true).build();
        assertEquals(request, copy);
        assertEquals(request.hashCode(), copy.hashCode());
        assertTrue(copy.headers().toString().contains("value"));
        var builder = HttpClient.newBuilder();
        assertThrows(IllegalArgumentException.class, () -> builder.priority(0));
        assertThrows(IllegalArgumentException.class, () -> builder.priority(257));
        try (var client = builder.priority(256).build()) {
            var websocket = client.newWebSocketBuilder();
            // The JDK checks the timeout while building the HTTP upgrade request.
            assertSame(websocket, websocket.connectTimeout(Duration.ZERO));
            var failure = assertThrows(CompletionException.class, () ->
                    websocket.buildAsync(URI.create("ws://example.invalid/"), new WebSocket.Listener() {}).join());
            assertInstanceOf(IllegalArgumentException.class, failure.getCause());
            assertSame(websocket, websocket.connectTimeout(Duration.ofSeconds(1)));
        }
    }
}
