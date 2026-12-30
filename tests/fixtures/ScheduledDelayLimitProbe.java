import java.util.concurrent.*;

public class ScheduledDelayLimitProbe {
    public static void main(String[] args) throws Exception {
        ScheduledThreadPoolExecutor pool = new ScheduledThreadPoolExecutor(1);
        CountDownLatch done = new CountDownLatch(1);
        try {
            ScheduledFuture<?> distant = pool.schedule(() -> {}, Long.MAX_VALUE, TimeUnit.SECONDS);
            long delay = distant.getDelay(TimeUnit.NANOSECONDS);
            if (delay <= 0 || delay > (Long.MAX_VALUE >>> 1)) throw new AssertionError();
            distant.cancel(false);
            ScheduledFuture<?> task = pool.scheduleWithFixedDelay(
                    () -> pool.submit(done::countDown), 0, Long.MAX_VALUE, TimeUnit.SECONDS);
            if (!done.await(10, TimeUnit.SECONDS)) throw new AssertionError();
            task.cancel(false);
            System.out.println("immediate task completed");
        } finally {
            pool.shutdownNow();
        }
    }
}
