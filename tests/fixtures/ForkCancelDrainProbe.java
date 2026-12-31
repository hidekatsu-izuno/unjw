import java.util.concurrent.*;
public class ForkCancelDrainProbe {
    static final class Pending extends RecursiveTask<Integer> {
        final boolean fail;
        int calls;
        boolean interrupt;
        Pending(boolean fail) { this.fail = fail; }
        protected Integer compute() { throw new AssertionError("pending task ran"); }
        @Override public boolean cancel(boolean mayInterrupt) {
            calls++;
            interrupt = mayInterrupt;
            if (fail) throw new IllegalStateException("cancel");
            return super.cancel(mayInterrupt);
        }
        String result() { return calls + "/" + interrupt + "/" + isCancelled(); }
    }

    public static void main(String[] args) throws Exception {
        ForkJoinPool pool = new ForkJoinPool(1);
        CountDownLatch started = new CountDownLatch(1);
        CountDownLatch release = new CountDownLatch(1);
        try {
            ForkJoinTask<Boolean> running = pool.submit(() -> {
                started.countDown();
                try {
                    return release.await(5, TimeUnit.SECONDS);
                } catch (InterruptedException e) {
                    return false;
                }
            });
            if (!started.await(3, TimeUnit.SECONDS)) throw new AssertionError("start");
            Pending first = new Pending(false);
            Pending middle = new Pending(true);
            Pending last = new Pending(false);
            pool.execute(first);
            pool.execute(middle);
            pool.execute(last);
            ForkJoinTask<Integer> queued = pool.submit(() -> 42);
            System.out.println("drained " + pool.shutdownNow().size());
            release.countDown();
            System.out.println("terminated " + pool.awaitTermination(3, TimeUnit.SECONDS));
            System.out.println("running " + running.isDone() + "/" + running.isCancelled());
            System.out.println(first.result() + " " + middle.result() + " " + last.result());
            System.out.println("queued " + queued.isDone() + "/" + queued.isCancelled());
        } finally {
            release.countDown();
            pool.shutdownNow();
        }
    }
}
