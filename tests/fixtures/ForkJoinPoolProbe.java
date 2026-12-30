import java.util.concurrent.*;

public class ForkJoinPoolProbe {
    static class Worker extends ForkJoinWorkerThread {
        Worker(ForkJoinPool pool) { super(pool); }
    }

    public static void main(String[] args) throws Exception {
        ForkJoinPool common = ForkJoinPool.commonPool();
        common.shutdown();
        System.out.println("common " + (common == ForkJoinPool.commonPool()) + "/" +
                (common.getParallelism() == ForkJoinPool.getCommonPoolParallelism()) + "/" +
                common.isShutdown() + "/" + common.awaitTermination(0, TimeUnit.SECONDS));
        System.out.println("common task " + common.submit(() -> "ready").join());
        ForkJoinPool.ForkJoinWorkerThreadFactory factory = Worker::new;
        Thread.UncaughtExceptionHandler handler = (thread, error) -> { throw new AssertionError(error); };
        ForkJoinPool pool = new ForkJoinPool(1, factory, handler, true);
        System.out.println("settings " + pool.getParallelism() + "/" + pool.getAsyncMode()
                + "/" + (pool.getFactory() == factory) + "/" + (pool.getUncaughtExceptionHandler() == handler));
        ForkJoinTask<String> result = pool.submit(() -> {
            Worker worker = (Worker) Thread.currentThread();
            return worker.isDaemon() + "/" + (worker.getPool() == pool) + "/" +
                    (worker.getUncaughtExceptionHandler() == handler);
        });
        System.out.println("worker " + result.get(10, TimeUnit.SECONDS) + "/" + result.isDone());
        System.out.println(pool.submit(() -> {}, "joined").join());
        System.out.println("local join " + pool.submit(() -> {
            Thread owner = Thread.currentThread();
            ForkJoinTask<Thread> child = ForkJoinTask.adapt(() -> Thread.currentThread());
            child.fork();
            return child.join() == owner;
        }).join());
        pool.shutdown();
        System.out.println("closed " + pool.isShutdown() + "/" + pool.awaitTermination(10, TimeUnit.SECONDS)
                + "/" + pool.isTerminated());
        try {
            pool.execute(() -> {});
            throw new AssertionError();
        } catch (RejectedExecutionException expected) {
            System.out.println("rejected");
        }
        try {
            new ForkJoinPool(0);
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {
            System.out.println("invalid");
        }
        ExecutorService other = Executors.newWorkStealingPool(2);
        System.out.println("factory " + ((ForkJoinPool) other).getAsyncMode() + "/" +
                other.submit(() -> Thread.currentThread() instanceof ForkJoinWorkerThread).get());
        other.shutdown();
        System.out.println(other.awaitTermination(10, TimeUnit.SECONDS));
    }
}
