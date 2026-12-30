import java.lang.invoke.MethodHandles;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.Executor;

public class CrossImageAsyncProbe {
    static final Runnable[] pending = new Runnable[2];
    static int submitted;
    static int runs;

    public static void main(String[] args) throws Exception {
        Executor executor = task -> pending[submitted++] = task;
        var result = CompletableFuture.supplyAsync(() -> {
            runs++;
            return "supplied";
        }, executor);
        var action = CompletableFuture.runAsync(() -> runs++, executor);
        try (var bytes = CrossImageAsyncProbe.class.getResourceAsStream("/async.bin")) {
            MethodHandles.lookup().defineHiddenClass(bytes.readAllBytes(), true);
        }
        if (!result.isDone() || !action.isDone()) throw new AssertionError();
        action.join();
        System.out.println(result.join());
        System.out.println(runs);
    }
}

final class AsyncInitializer {
    static {
        for (Runnable task : CrossImageAsyncProbe.pending) {
            task.run();
            task.run();
        }
    }
}
