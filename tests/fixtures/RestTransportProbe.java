import jakarta.ws.rs.ProcessingException;
import jakarta.ws.rs.RuntimeType;
import jakarta.ws.rs.WebApplicationException;
import jakarta.ws.rs.client.ClientBuilder;
import jakarta.ws.rs.client.Entity;
import jakarta.ws.rs.client.CompletionStageRxInvoker;
import jakarta.ws.rs.client.InvocationCallback;
import jakarta.ws.rs.client.Invocation;
import jakarta.ws.rs.client.RxInvoker;
import jakarta.ws.rs.client.RxInvokerProvider;
import jakarta.ws.rs.client.SyncInvoker;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.AbstractExecutorService;
import jakarta.ws.rs.core.GenericType;
import jakarta.ws.rs.core.Response;
import java.util.concurrent.TimeUnit;

public class RestTransportProbe {
    static void check(boolean ok, String detail) {
        if (!ok) throw new AssertionError(detail);
    }

    static String selected = "";
    public static class Reactive implements RxInvokerProvider<CompletionStageRxInvoker> {
        ExecutorService expected;
        public boolean isProviderFor(Class<?> type) {
            selected += "r";
            return type == RxInvoker.class;
        }
        public CompletionStageRxInvoker getRxInvoker(SyncInvoker sync, ExecutorService executor) {
            check(expected == executor, "executor identity");
            selected += "!";
            return ((Invocation.Builder)sync).rx();
        }
    }
    public static class Skip extends Reactive {
        public boolean isProviderFor(Class<?> type) { selected += "s"; return false; }
    }
    public static class Last extends Reactive {
        public boolean isProviderFor(Class<?> type) { selected += "l"; return false; }
    }
    static class Queued extends AbstractExecutorService {
        Runnable pending;
        boolean stopped;
        public void execute(Runnable work) {
            check(pending == null, "unexpected extra task");
            pending = work;
        }
        void drain() {
            Runnable task = pending;
            pending = null;
            task.run();
        }
        public void shutdown() { stopped = true; }
        public java.util.List<Runnable> shutdownNow() { shutdown(); return java.util.List.of(); }
        public boolean isShutdown() { return stopped; }
        public boolean isTerminated() { return stopped; }
        public boolean awaitTermination(long timeout, TimeUnit unit) { return stopped; }
    }

    static abstract class Listener<T> implements InvocationCallback<T> {
        int successes, failures;
        T value;
        Throwable error;
        public void completed(T result) { successes++; value = result; }
        public void failed(Throwable t) { failures++; error = t; }
    }
    static class TextListener extends Listener<String> {}

    public static void main(String[] args) throws Exception {
        var builder = ClientBuilder.newBuilder().connectTimeout(5, TimeUnit.SECONDS)
            .readTimeout(5, TimeUnit.SECONDS).property("test", "original");
        if (args[0].startsWith("https:")) builder.sslContext(javax.net.ssl.SSLContext.getDefault());
        var client = builder.build();
        builder.property("test", "changed");
        check(client.getConfiguration().getRuntimeType() == RuntimeType.CLIENT, "runtime");
        check("original".equals(client.getConfiguration().getProperty("test")), "snapshot");
        try (var copy = ClientBuilder.newClient(client.getConfiguration())) {
            check("original".equals(copy.getConfiguration().getProperty("test")), "configuration copy");
            copy.property("test", null);
            check(!copy.getConfiguration().hasProperty("test"), "remove");
            check("original".equals(client.getConfiguration().getProperty("test")), "independent copy");
        }
        var root = client.target(args[0]);
        var target = root.path("books/{id}").resolveTemplate("id", 5).queryParam("a", "b");
        check(target.getUri().toString().endsWith("/books/5?a=b"), "path");
        check(!root.getUri().toString().contains("books"), "mutated");
        var request = target.request("text/plain").header("X-Count", 3);
        var pending = request.buildGet();
        if (args.length > 1) {
            try { pending.invoke(); throw new AssertionError("network allowed"); }
            catch (ProcessingException expected) {}
            var callback = new TextListener();
            try { pending.submit(callback).get(); throw new AssertionError("async network allowed"); }
            catch (ExecutionException expected) {
                check(expected.getCause() instanceof ProcessingException, "denial exception");
                check(callback.failures == 1 && callback.successes == 0
                    && callback.error instanceof ProcessingException, "denial callback");
            }
            System.out.println("denied");
            return;
        }
        try (Response reply = pending.invoke()) {
            check(reply.getStatus() == 200, "status");
            check("ok".equals(reply.getHeaderString("X-STATUS")), "headers");
            check("café".equals(reply.readEntity(String.class)), "decode");
        }
        check("café".equals(request.get(new GenericType<String>(String.class))), "typed");
        check("sent".equals(root.path("echo").request().post(Entity.text("café"), String.class)), "post");
        try { root.path("missing").request().get(String.class); throw new AssertionError("error status"); }
        catch (WebApplicationException expected) {
            try (Response response = expected.getResponse()) {
                check(response.getStatus() == 404, "missing");
                check("missing".equals(response.readEntity(String.class)), "error body");
            }
        }
        try (Response response = pending.submit().get()) {
            check(response.getStatus() == 200, "async response");
        }
        check("café".equals(pending.submit(String.class).get()), "typed future");
        check("café".equals(request.async().get(new GenericType<String>(String.class)).get()), "generic future");
        var callback = new TextListener();
        check("café".equals(request.async().get(callback).get()), "callback future");
        check(callback.successes == 1 && callback.failures == 0 && "café".equals(callback.value), "callback");
        check("sent".equals(root.path("echo").request().rx()
            .post(Entity.text("café"), String.class).toCompletableFuture().join()), "rx post");
        check("café".equals(request.rx(CompletionStageRxInvoker.class)
            .method("GET", String.class).toCompletableFuture().join()), "rx class");
        var failed = new TextListener();
        try { root.path("missing").request().async().get(failed).get(); throw new AssertionError("async error"); }
        catch (ExecutionException expected) {
            check(expected.getCause() instanceof WebApplicationException, "future error");
            check(failed.failures == 1 && failed.successes == 0 && failed.error instanceof WebApplicationException,
                "failed callback");
            ((WebApplicationException)failed.error).getResponse().close();
        }
        var original = root.path("original");
        var reactive = root.path("selected").register(Last.class, 200)
            .register(new Reactive(), 100).register(Skip.class, 50);
        var snapshot = reactive.path("child");
        check(snapshot.getConfiguration().getContracts(Reactive.class).get(RxInvokerProvider.class) == 100,
            "rx provider priority");
        check(snapshot.request().rx(RxInvoker.class) instanceof CompletionStageRxInvoker, "custom rx");
        check("sr!".equals(selected), "provider order " + selected);
        try { original.request().rx(RxInvoker.class); throw new AssertionError("leaked registration"); }
        catch (IllegalStateException expected) {}
        selected = "";
        check(snapshot.request().rx(CompletionStageRxInvoker.class) != null, "fallback");
        check("srl".equals(selected), "unmatched providers");
        var executor = new Queued();
        try {
            var other = builder.executorService(executor).build();
            try {
                var provider = new Reactive();
                provider.expected = executor;
                selected = "";
                var builder2 = other.target(args[0]).register(provider, RxInvokerProvider.class)
                    .request().header("X-Count", 9);
                builder2.rx(RxInvoker.class);
                check("r!".equals(selected), "provider with executor");
                var future = builder2.async().get(String.class);
                check(!future.isDone() && executor.pending != null, "queued");
                builder2.header("X-Count", 10);
                executor.drain();
                check("café".equals(future.get()), "executor");
                var cancelled = builder2.buildGet().submit();
                check(cancelled.cancel(false), "cancel pending");
                executor.drain();
                check(cancelled.isCancelled(), "cancelled");
            } finally { other.close(); }
            check(!executor.isShutdown(), "caller owns executor");
        } finally { executor.shutdownNow(); }
        client.close();
        client.close();
        try { pending.submit(); throw new AssertionError("closed submit"); }
        catch (IllegalStateException expected) {}
        try { pending.invoke(); throw new AssertionError("closed invocation"); }
        catch (IllegalStateException expected) {}
        try { root.request(); throw new AssertionError("closed target"); }
        catch (IllegalStateException expected) {}
        System.out.println("ok");
    }
}
