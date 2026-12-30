import java.security.PrivilegedAction;
import java.security.PrivilegedExceptionAction;
import java.util.concurrent.*;

@SuppressWarnings("removal")
public class ExecutorAdaptersProbe {
    public static void main(String[] args) throws Exception {
        int[] calls = {0};
        Runnable task = () -> calls[0]++;
        System.out.println(Executors.callable(task).call() == null);
        System.out.println(Executors.callable(task, "result").call() + ":" + calls[0]);
        System.out.println(Executors.callable((PrivilegedAction<String>) () -> "action").call());
        Callable<Object> fail = Executors.callable((PrivilegedExceptionAction<String>) () -> {
            throw new Exception("checked");
        });
        try {
            fail.call();
            throw new AssertionError();
        } catch (Exception e) {
            System.out.println(e.getMessage());
        }
        try {
            Executors.callable((Runnable) null);
            throw new AssertionError();
        } catch (NullPointerException expected) {
            System.out.println("null");
        }
        System.out.println(Executors.privilegedCallable(() -> "plain").call());
        Thread current = Thread.currentThread();
        ClassLoader original = current.getContextClassLoader();
        ThreadFactory factory = Executors.privilegedThreadFactory();
        Callable<Boolean> loader = Executors.privilegedCallableUsingCurrentClassLoader(
                () -> current.getContextClassLoader() == original);
        Callable<Object> failing = Executors.privilegedCallableUsingCurrentClassLoader(fail);
        current.setContextClassLoader(null);
        try {
            boolean[] loaded = {false};
            Thread worker = factory.newThread(() -> loaded[0] = Thread.currentThread().getContextClassLoader() == original);
            System.out.println(worker.getContextClassLoader() == original);
            worker.start();
            worker.join();
            System.out.println(loaded[0]);
            ExecutorService pool = Executors.newSingleThreadExecutor(factory);
            try {
                CountDownLatch done = new CountDownLatch(1);
                pool.execute(new Runnable() {
                    public void run() {
                        loaded[0] = Thread.currentThread().getContextClassLoader() == original;
                        done.countDown();
                    }
                });
                System.out.println(done.await(10, TimeUnit.SECONDS) + ":" + loaded[0]);
            } finally {
                pool.shutdownNow();
            }
            System.out.println(loader.call() + ":" + (current.getContextClassLoader() == null));
            try {
                failing.call();
                throw new AssertionError();
            } catch (Exception expected) {
                System.out.println(expected.getMessage() + ":" + (current.getContextClassLoader() == null));
            }
        } finally {
            current.setContextClassLoader(original);
        }
        ScheduledThreadPoolExecutor scheduled = new ScheduledThreadPoolExecutor(1);
        System.out.println(scheduled.getQueue().size());
        scheduled.shutdown();
        System.out.println(scheduled.isShutdown() + ":" + scheduled.shutdownNow().size());
    }
}
