import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

public class ForkPoolTimeoutProbe {
    static void saturated(boolean queued) throws Exception {
        try (ForkJoinPool pool = new ForkJoinPool(1)) {
            CountDownLatch release = new CountDownLatch(1);
            CountDownLatch ready = new CountDownLatch(1);
            AtomicInteger runs = new AtomicInteger();
            try {
                if (queued) {
                    pool.submit(() -> {
                        ready.countDown();
                        return release.await(5, TimeUnit.SECONDS);
                    });
                    if (!ready.await(2, TimeUnit.SECONDS)) throw new AssertionError("no worker");
                }
                ForkJoinTask<Integer> task = pool.submitWithTimeout(() -> {
                    runs.incrementAndGet();
                    ready.countDown();
                    release.await(5, TimeUnit.SECONDS);
                    return 10;
                }, 200, TimeUnit.MILLISECONDS, pending -> {
                    if (ForkJoinTask.getPool() != null || !Thread.currentThread().isDaemon())
                        throw new AssertionError("timeout callback needs an independent daemon");
                    pending.complete(42);
                });
                if (!ready.await(2, TimeUnit.SECONDS)) throw new AssertionError("not running");
                System.out.println("timeout " + queued + "/" + task.get(3, TimeUnit.SECONDS));
                release.countDown();
                pool.submit(() -> 1).get(3, TimeUnit.SECONDS);
                System.out.println("runs " + runs.get() + "/" + task.get());
            } finally {
                release.countDown();
            }
        }
    }

    static void countDelayed() throws Exception {
        try (ForkJoinPool pool = new ForkJoinPool(1)) {
            CountDownLatch release = new CountDownLatch(1);
            CountDownLatch ready = new CountDownLatch(1);
            try {
                pool.submit(() -> {
                    ready.countDown();
                    return release.await(5, TimeUnit.SECONDS);
                });
                if (!ready.await(2, TimeUnit.SECONDS)) throw new AssertionError("no worker");
                pool.submit(() -> 1);
                System.out.println("queued " + pool.getDelayedTaskCount());
                ScheduledFuture<?> timer = pool.schedule(() -> 1, 4, TimeUnit.SECONDS);
                try {
                    pool.submitWithTimeout(() -> 2, 4, TimeUnit.SECONDS, null);
                    awaitCount(pool, 2);
                } finally {
                    timer.cancel(false);
                }
                awaitCount(pool, 1);
            } finally {
                release.countDown();
            }
        }
    }

    static void awaitCount(ForkJoinPool pool, long expected) throws Exception {
        for (int i = 0; i < 100 && pool.getDelayedTaskCount() != expected; i++) Thread.sleep(10);
        System.out.println("delayed " + pool.getDelayedTaskCount());
    }

    public static void main(String[] args) throws Exception {
        countDelayed();
        saturated(false);
        saturated(true);
        try (ForkJoinPool pool = new ForkJoinPool(3)) {
            CountDownLatch release = new CountDownLatch(1);
            Callable<Integer> delayed = () -> {
                release.await(4, TimeUnit.SECONDS);
                return 10;
            };
            try {
                ForkJoinTask<Integer> cancelled = pool.submitWithTimeout(delayed, 50, TimeUnit.MILLISECONDS, null);
                try {
                    cancelled.get(3, TimeUnit.SECONDS);
                    throw new AssertionError("not cancelled");
                } catch (ExecutionException expected) {
                    System.out.println(expected.getCause() instanceof CancellationException);
                    System.out.println(cancelled.isCancelled());
                }
                try {
                    cancelled.get();
                    throw new AssertionError("not cancelled");
                } catch (ExecutionException expected) {
                    System.out.println(expected.getCause() instanceof CancellationException);
                }
                ForkJoinTask<Integer> plain = ForkJoinTask.adapt(() -> 1);
                plain.cancel(false);
                try {
                    plain.get();
                    throw new AssertionError("not cancelled");
                } catch (CancellationException expected) {
                    System.out.println("plain");
                }
                ForkJoinTask<Integer> fallback = pool.submitWithTimeout(delayed, 50, TimeUnit.MILLISECONDS,
                        task -> task.complete(42));
                System.out.println(fallback.get(3, TimeUnit.SECONDS));
            } finally {
                release.countDown();
            }
        }
    }
}
