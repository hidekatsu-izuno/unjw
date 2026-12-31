// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.ws.rs.client.*;
import jakarta.ws.rs.core.GenericType;
import jakarta.ws.rs.core.Response;
import java.util.concurrent.CompletionStage;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.AfterAll;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ClientInvocationTest {
    private static Client client;

    @BeforeAll
    static void createClient() {
        client = ClientBuilder.newClient();
        // Abort before transport. Echo the actual verb and entity into a response header.
        client.register((ClientRequestFilter) request -> request.abortWith(
                Response.status(202).header("X-Request", request.getMethod()
                        + (request.hasEntity() ? ":" + request.getEntity() : "")).build()));
    }

    @AfterAll
    static void closeClient() {
        client.close();
    }

    private static Invocation.Builder request() {
        return client.target("http://127.0.0.1:1/test").request();
    }

    private static void check(String expected, Response response) {
        try (response) {
            assertEquals(202, response.getStatus());
            assertEquals(expected, response.getHeaderString("X-Request"));
        }
    }

    @Test
    void syncInvokerPut() throws Exception {
        SyncInvoker invoker = request();
        check("PUT:data", invoker.put(Entity.text("data")));
        check("PUT:data", invoker.put(Entity.text("data"), new GenericType<Response>() {}));
        check("PUT:data", invoker.put(Entity.text("data"), Response.class));
    }

    @Test
    void syncInvokerDelete() throws Exception {
        SyncInvoker invoker = request();
        check("DELETE", invoker.delete());
        check("DELETE", invoker.delete(new GenericType<Response>() {}));
        check("DELETE", invoker.delete(Response.class));
    }

    @Test
    void syncInvokerOptions() throws Exception {
        SyncInvoker invoker = request();
        check("OPTIONS", invoker.options());
        check("OPTIONS", invoker.options(new GenericType<Response>() {}));
        check("OPTIONS", invoker.options(Response.class));
    }

    @Test
    void syncInvokerHead() throws Exception {
        SyncInvoker invoker = request();
        check("HEAD", invoker.head());
    }

    @Test
    void syncInvokerMethod() throws Exception {
        SyncInvoker invoker = request();
        check("OPTIONS", invoker.method("OPTIONS"));
        check("PATCH:data", invoker.method("PATCH", Entity.text("data")));
        check("PATCH:data", invoker.method("PATCH", Entity.text("data"), new GenericType<Response>() {}));
        check("PATCH:data", invoker.method("PATCH", Entity.text("data"), Response.class));
        invoker = request();
        check("OPTIONS", invoker.method("OPTIONS", new GenericType<Response>() {}));
        check("OPTIONS", invoker.method("OPTIONS", Response.class));
    }

    @Test
    void syncInvokerTrace() throws Exception {
        SyncInvoker invoker = request();
        check("TRACE", invoker.trace());
        check("TRACE", invoker.trace(new GenericType<Response>() {}));
        check("TRACE", invoker.trace(Response.class));
    }

    @Test
    void asyncInvokerGet() throws Exception {
        AsyncInvoker invoker = request().async();
        check("GET", invoker.get().get(10, TimeUnit.SECONDS));
    }

    @Test
    void asyncInvokerPut() throws Exception {
        AsyncInvoker invoker = request().async();
        check("PUT:data", invoker.put(Entity.text("data")).get(10, TimeUnit.SECONDS));
        check("PUT:data", invoker.put(Entity.text("data"), new GenericType<Response>() {}).get(10, TimeUnit.SECONDS));
        check("PUT:data", invoker.put(Entity.text("data"), Response.class).get(10, TimeUnit.SECONDS));
    }

    @Test
    void asyncInvokerPost() throws Exception {
        AsyncInvoker invoker = request().async();
        check("POST:data", invoker.post(Entity.text("data")).get(10, TimeUnit.SECONDS));
        check("POST:data", invoker.post(Entity.text("data"), new GenericType<Response>() {}).get(10, TimeUnit.SECONDS));
        check("POST:data", invoker.post(Entity.text("data"), Response.class).get(10, TimeUnit.SECONDS));
    }

    @Test
    void asyncInvokerDelete() throws Exception {
        AsyncInvoker invoker = request().async();
        check("DELETE", invoker.delete().get(10, TimeUnit.SECONDS));
        check("DELETE", invoker.delete(new GenericType<Response>() {}).get(10, TimeUnit.SECONDS));
        check("DELETE", invoker.delete(Response.class).get(10, TimeUnit.SECONDS));
    }

    @Test
    void asyncInvokerOptions() throws Exception {
        AsyncInvoker invoker = request().async();
        check("OPTIONS", invoker.options().get(10, TimeUnit.SECONDS));
        check("OPTIONS", invoker.options(new GenericType<Response>() {}).get(10, TimeUnit.SECONDS));
        check("OPTIONS", invoker.options(Response.class).get(10, TimeUnit.SECONDS));
    }

    @Test
    void asyncInvokerHead() throws Exception {
        AsyncInvoker invoker = request().async();
        check("HEAD", invoker.head().get(10, TimeUnit.SECONDS));
    }

    @Test
    void asyncInvokerMethod() throws Exception {
        AsyncInvoker invoker = request().async();
        check("OPTIONS", invoker.method("OPTIONS").get(10, TimeUnit.SECONDS));
        check("PATCH:data", invoker.method("PATCH", Entity.text("data")).get(10, TimeUnit.SECONDS));
        check("PATCH:data", invoker.method("PATCH", Entity.text("data"), new GenericType<Response>() {}).get(10, TimeUnit.SECONDS));
        check("PATCH:data", invoker.method("PATCH", Entity.text("data"), Response.class).get(10, TimeUnit.SECONDS));
        invoker = request().async();
        check("OPTIONS", invoker.method("OPTIONS", new GenericType<Response>() {}).get(10, TimeUnit.SECONDS));
        check("OPTIONS", invoker.method("OPTIONS", Response.class).get(10, TimeUnit.SECONDS));
    }

    @Test
    void asyncInvokerTrace() throws Exception {
        AsyncInvoker invoker = request().async();
        check("TRACE", invoker.trace().get(10, TimeUnit.SECONDS));
        check("TRACE", invoker.trace(new GenericType<Response>() {}).get(10, TimeUnit.SECONDS));
        check("TRACE", invoker.trace(Response.class).get(10, TimeUnit.SECONDS));
    }

    @Test
    void completionStageRxInvokerGet() throws Exception {
        CompletionStageRxInvoker invoker = request().rx();
        check("GET", invoker.get().toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("GET", invoker.get(new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("GET", invoker.get(Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void completionStageRxInvokerPut() throws Exception {
        CompletionStageRxInvoker invoker = request().rx();
        check("PUT:data", invoker.put(Entity.text("data")).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("PUT:data", invoker.put(Entity.text("data"), new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("PUT:data", invoker.put(Entity.text("data"), Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void completionStageRxInvokerPost() throws Exception {
        CompletionStageRxInvoker invoker = request().rx();
        check("POST:data", invoker.post(Entity.text("data")).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("POST:data", invoker.post(Entity.text("data"), new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void completionStageRxInvokerDelete() throws Exception {
        CompletionStageRxInvoker invoker = request().rx();
        check("DELETE", invoker.delete().toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("DELETE", invoker.delete(new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("DELETE", invoker.delete(Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void completionStageRxInvokerOptions() throws Exception {
        CompletionStageRxInvoker invoker = request().rx();
        check("OPTIONS", invoker.options().toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("OPTIONS", invoker.options(new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("OPTIONS", invoker.options(Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void completionStageRxInvokerHead() throws Exception {
        CompletionStageRxInvoker invoker = request().rx();
        check("HEAD", invoker.head().toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void completionStageRxInvokerMethod() throws Exception {
        CompletionStageRxInvoker invoker = request().rx();
        check("OPTIONS", invoker.method("OPTIONS").toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("PATCH:data", invoker.method("PATCH", Entity.text("data")).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("PATCH:data", invoker.method("PATCH", Entity.text("data"), new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("PATCH:data", invoker.method("PATCH", Entity.text("data"), Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
        invoker = request().rx();
        check("OPTIONS", invoker.method("OPTIONS", new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void completionStageRxInvokerTrace() throws Exception {
        CompletionStageRxInvoker invoker = request().rx();
        check("TRACE", invoker.trace().toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("TRACE", invoker.trace(new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("TRACE", invoker.trace(Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void rxInvokerGet() throws Exception {
        RxInvoker<CompletionStage> invoker = request().rx();
        check("GET", (Response) invoker.get().toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("GET", (Response) invoker.get(new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("GET", (Response) invoker.get(Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void rxInvokerPut() throws Exception {
        RxInvoker<CompletionStage> invoker = request().rx();
        check("PUT:data", (Response) invoker.put(Entity.text("data")).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("PUT:data", (Response) invoker.put(Entity.text("data"), new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("PUT:data", (Response) invoker.put(Entity.text("data"), Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void rxInvokerPost() throws Exception {
        RxInvoker<CompletionStage> invoker = request().rx();
        check("POST:data", (Response) invoker.post(Entity.text("data")).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("POST:data", (Response) invoker.post(Entity.text("data"), new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("POST:data", (Response) invoker.post(Entity.text("data"), Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void rxInvokerDelete() throws Exception {
        RxInvoker<CompletionStage> invoker = request().rx();
        check("DELETE", (Response) invoker.delete().toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("DELETE", (Response) invoker.delete(new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("DELETE", (Response) invoker.delete(Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void rxInvokerOptions() throws Exception {
        RxInvoker<CompletionStage> invoker = request().rx();
        check("OPTIONS", (Response) invoker.options().toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("OPTIONS", (Response) invoker.options(new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("OPTIONS", (Response) invoker.options(Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void rxInvokerHead() throws Exception {
        RxInvoker<CompletionStage> invoker = request().rx();
        check("HEAD", (Response) invoker.head().toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void rxInvokerMethod() throws Exception {
        RxInvoker<CompletionStage> invoker = request().rx();
        check("OPTIONS", (Response) invoker.method("OPTIONS").toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("PATCH:data", (Response) invoker.method("PATCH", Entity.text("data")).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("PATCH:data", (Response) invoker.method("PATCH", Entity.text("data"), new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("PATCH:data", (Response) invoker.method("PATCH", Entity.text("data"), Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
        invoker = request().rx();
        check("OPTIONS", (Response) invoker.method("OPTIONS", new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("OPTIONS", (Response) invoker.method("OPTIONS", Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    @Test
    void rxInvokerTrace() throws Exception {
        RxInvoker<CompletionStage> invoker = request().rx();
        check("TRACE", (Response) invoker.trace().toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("TRACE", (Response) invoker.trace(new GenericType<Response>() {}).toCompletableFuture().get(10, TimeUnit.SECONDS));
        check("TRACE", (Response) invoker.trace(Response.class).toCompletableFuture().get(10, TimeUnit.SECONDS));
    }

    private static class Callback implements InvocationCallback<Response> {
        private final java.util.concurrent.CompletableFuture<Response> result =
                new java.util.concurrent.CompletableFuture<>();

        public void completed(Response response) { result.complete(response); }
        public void failed(Throwable failure) { result.completeExceptionally(failure); }

        void verify(String verb, java.util.concurrent.Future<Response> request) throws Exception {
            Response response = result.get(10, TimeUnit.SECONDS);
            assertSame(response, request.get(10, TimeUnit.SECONDS));
            check(verb, response);
        }
    }

    @Test
    void asyncCallbacksReceiveTheSameResponseAsTheReturnedFuture() throws Exception {
        Callback callback = new Callback();
        callback.verify("DELETE", request().async().delete(callback));
        callback = new Callback();
        callback.verify("HEAD", request().async().head(callback));
        callback = new Callback();
        callback.verify("OPTIONS", request().async().options(callback));
        callback = new Callback();
        callback.verify("TRACE", request().async().trace(callback));
        callback = new Callback();
        callback.verify("POST:data", request().async().post(Entity.text("data"), callback));
        callback = new Callback();
        callback.verify("PUT:data", request().async().put(Entity.text("data"), callback));
        callback = new Callback();
        callback.verify("OPTIONS", request().async().method("OPTIONS", callback));
        callback = new Callback();
        callback.verify("PATCH:data", request().async().method("PATCH", Entity.text("data"), callback));
    }

    @Test
    void preparedInvocationsKeepTheirVerbAndBody() throws Exception {
        GenericType<Response> type = new GenericType<Response>() {};
        check("DELETE", request().buildDelete().invoke(type));
        check("PUT:data", request().buildPut(Entity.text("data")).submit(type).get(10, TimeUnit.SECONDS));
        check("OPTIONS", request().build("OPTIONS").invoke(type));
        check("PATCH:data", request().build("PATCH", Entity.text("data")).invoke(type));
    }

    @Test
    void templateResolutionKeepsOriginalTargetAndEscapesSlashes() {
        java.net.URI base = java.net.URI.create("https://example.org/items");
        WebTarget source = client.target(base).path("{name}");
        java.util.Map<String, Object> values = java.util.Map.of("name", "a/b");
        java.util.Map<String, Object> encoded = java.util.Map.of("name", "a%2Fb");
        String escaped = "https://example.org/items/a%2Fb";
        assertEquals(escaped, source.resolveTemplate("name", "a/b", true).getUri().toString());
        assertEquals(escaped, source.resolveTemplateFromEncoded("name", "a%2Fb").getUri().toString());
        assertEquals(escaped, source.resolveTemplates(values).getUri().toString());
        assertEquals(escaped, source.resolveTemplatesFromEncoded(encoded).getUri().toString());
        assertEquals("https://example.org/items/a/b", source.resolveTemplates(values, false).getUri().toString());
        assertEquals("https://example.org/items/next", source.getUriBuilder().build("next").toString());
        assertEquals("/items;key=value",
                client.target(jakarta.ws.rs.core.UriBuilder.fromUri(base)).matrixParam("key", "value").getUri().getPath());
        var link = jakarta.ws.rs.core.Link.fromUri(base).build();
        assertEquals(base, client.target(link).getUri());
    }
}
