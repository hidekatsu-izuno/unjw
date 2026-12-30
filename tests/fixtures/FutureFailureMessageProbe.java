import java.util.concurrent.*;

public class FutureFailureMessageProbe {
    static class Failure extends RuntimeException {
        public String getMessage() {
            throw new IllegalStateException("malformed");
        }
    }

    static void check(Throwable wrapper, Throwable cause) {
        if (wrapper.getCause() != cause || !"".equals(wrapper.getMessage()))
            throw new AssertionError();
        Throwable[] suppressed = wrapper.getSuppressed();
        if (suppressed.length != 1 || !(suppressed[0] instanceof IllegalStateException))
            throw new AssertionError();
        System.out.println(wrapper.getClass().getName() + " " + suppressed[0].getMessage());
    }

    public static void main(String[] args) throws Exception {
        Failure cause = new Failure();
        CompletableFuture<String> source = new CompletableFuture<>();
        CompletableFuture<String> dependent = source.thenApply(String::trim);
        source.completeExceptionally(cause);
        try {
            dependent.join();
            throw new AssertionError();
        } catch (CompletionException wrapper) {
            check(wrapper, cause);
        }
        try {
            source.get();
            throw new AssertionError();
        } catch (ExecutionException wrapper) {
            check(wrapper, cause);
        }
        try {
            new CompletionException(cause);
            throw new AssertionError();
        } catch (IllegalStateException expected) {
            System.out.println(expected.getMessage());
        }
    }
}
