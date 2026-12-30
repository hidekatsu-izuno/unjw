import java.util.concurrent.*;

public class ForkJoinScheduleProbe {
    static void shutdownDelayedTasks() throws InterruptedException {
        try (ForkJoinPool pool = new ForkJoinPool(2)) {
            Runnable unexpected = () -> { throw new AssertionError(); };
            TimeUnit unit = TimeUnit.SECONDS;
            ScheduledFuture<?>[] tasks = {
                pool.schedule(unexpected, 100, unit),
                pool.schedule(() -> "late", 100, unit),
                pool.scheduleAtFixedRate(unexpected, 100, 1, unit),
                pool.scheduleWithFixedDelay(unexpected, 100, 1, unit)
            };
            System.out.println(pool.shutdownNow().isEmpty());
            System.out.println(pool.awaitTermination(10, unit));
            for (ScheduledFuture<?> task : tasks)
                System.out.println(task.isDone() + "/" + task.isCancelled());
        }
    }

    public static void main(String[] args) throws Exception {
        try (ForkJoinPool pool = new ForkJoinPool(2)) {
            ScheduledExecutorService executor = pool;
            ScheduledFuture<String> future = executor.schedule(() -> "scheduled", 1, TimeUnit.MILLISECONDS);
            System.out.println(future.get(10, TimeUnit.SECONDS));
            ScheduledFuture<?> pending = pool.schedule(() -> { throw new AssertionError(); }, 1, TimeUnit.DAYS);
            System.out.println(pending.cancel(false) + "/" + pending.isCancelled());
        }
        shutdownDelayedTasks();
        ForkJoinPool.commonPool().close();
        System.out.println(ForkJoinPool.commonPool().isShutdown());
    }
}
