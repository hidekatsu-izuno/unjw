import java.util.Arrays;
import java.util.List;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

public class ForkBulkInterruptProbe {
    static void check(ForkJoinPool pool, boolean before) throws Exception {
        Thread caller = Thread.currentThread();
        AtomicInteger calls = new AtomicInteger();
        CountDownLatch start = new CountDownLatch(1);
        Thread interrupter = new Thread(() -> {
            try {
                start.await();
                caller.interrupt();
            } catch (InterruptedException e) {
                throw new AssertionError(e);
            }
        });
        if (before) caller.interrupt();
        else interrupter.start();
        List<Callable<Integer>> jobs = Arrays.asList(() -> {
            calls.incrementAndGet();
            start.countDown();
            if (!before) interrupter.join();
            return 11;
        }, () -> {
            calls.incrementAndGet();
            throw new IllegalStateException("failed");
        }, () -> {
            calls.incrementAndGet();
            return 33;
        });
        List<Future<Integer>> result = pool.invokeAllUninterruptibly(jobs);
        System.out.println(before + "/" + Thread.interrupted() + "/" + calls.get()
                + "/" + result.get(0).get() + "/" + result.get(2).get());
        try {
            result.get(1).get();
            throw new AssertionError("missing failure");
        } catch (ExecutionException e) {
            System.out.println(e.getCause().getClass().getSimpleName());
        }
    }

    public static void main(String[] args) throws Exception {
        ForkJoinPool pool = new ForkJoinPool(1);
        try {
            check(pool, true);
            check(pool, false);
            System.out.println(pool.submit(() -> {
                StringBuilder order = new StringBuilder();
                List<Callable<Integer>> jobs = Arrays.asList(() -> order.append('A').length(),
                        () -> order.append('B').length());
                List<Future<Integer>> results = pool.invokeAllUninterruptibly(jobs);
                return order + "/" + results.get(0).get() + "/" + results.get(1).get();
            }).get(4, TimeUnit.SECONDS));
            Thread.currentThread().interrupt();
            System.out.println(pool.invokeAllUninterruptibly(java.util.Collections.emptyList()).size() + "/" + Thread.interrupted());
        } finally {
            pool.shutdownNow();
            if (!pool.awaitTermination(5, TimeUnit.SECONDS)) throw new AssertionError("shutdown");
        }
    }
}
