import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ForkJoinPool;
import java.util.concurrent.ForkJoinWorkerThread;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;

public class ForkJoinWorkerFailureProbe {
    static final class FailedStart extends Error {}
    static final class Worker extends ForkJoinWorkerThread {
        Worker(ForkJoinPool pool) { super(pool); }

        @Override protected void onStart() {
            super.onStart();
            throw new FailedStart();
        }

        @Override protected void onTermination(Throwable failure) {
            if (failure instanceof FailedStart) System.out.println("termination hook");
            super.onTermination(failure);
        }
    }

    public static void main(String[] args) throws Exception {
        CountDownLatch handled = new CountDownLatch(1);
        AtomicInteger calls = new AtomicInteger();
        ForkJoinPool pool = new ForkJoinPool(1,
            p -> calls.getAndIncrement() == 0 ? new Worker(p) : null,
            new Thread.UncaughtExceptionHandler() {
                public void uncaughtException(Thread worker, Throwable error) {
                    if (worker instanceof Worker && error instanceof FailedStart) handled.countDown();
                }
            }, false);
        try {
            pool.execute(() -> { throw new AssertionError(); });
            if (!handled.await(5, TimeUnit.SECONDS)) throw new AssertionError();
            System.out.println("handler notified");
        } finally {
            pool.shutdownNow();
        }
        if (!pool.awaitTermination(5, TimeUnit.SECONDS)) throw new AssertionError();
        System.out.println("terminated");
    }
}
