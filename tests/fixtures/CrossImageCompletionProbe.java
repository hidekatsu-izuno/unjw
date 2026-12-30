import java.lang.invoke.MethodHandles;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.TimeUnit;

public class CrossImageCompletionProbe {
    static final CompletableFuture<String> source = new CompletableFuture<>();
    static final CompletableFuture<String> timed = new CompletableFuture<>();

    public static void main(String[] args) throws Exception {
        var observer = source.whenComplete((value, failure) -> {
            if (failure != null || !"done".equals(value)) throw new AssertionError();
            System.out.println("observed " + value);
        });
        try (var bytes = CrossImageCompletionProbe.class.getResourceAsStream("/complete.bin")) {
            MethodHandles.lookup().defineHiddenClass(bytes.readAllBytes(), true);
        }
        if (!observer.isDone()) throw new AssertionError();
        System.out.println(observer.join());
        System.out.println(timed.get(5, TimeUnit.SECONDS));
    }
}

final class CompletionInitializer {
    static {
        CrossImageCompletionProbe.source.complete("done");
        CrossImageCompletionProbe.timed.completeOnTimeout("timed", 10, TimeUnit.MILLISECONDS);
    }
}
