import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

public class PerTaskExecutorProbe {
    static void check(ExecutorService service) throws Exception {
        try (service) {
            Callable<Thread> task = Thread::currentThread;
            Thread first = service.submit(task).get();
            Thread second = service.submit(task).get();
            System.out.println(first.isVirtual() + ":" + second.isVirtual() + ":" + (first != second));
        }
        System.out.println(service.isTerminated());
        try {
            service.execute(() -> {});
            throw new AssertionError();
        } catch (RejectedExecutionException expected) {
            System.out.println("rejected");
        }
    }

    static void failure() throws Exception {
        AtomicInteger threads = new AtomicInteger();
        CountDownLatch failed = new CountDownLatch(1);
        try (ExecutorService service = Executors.newThreadPerTaskExecutor(command -> {
            threads.incrementAndGet();
            Thread thread = new Thread(command);
            thread.setUncaughtExceptionHandler((t, e) -> failed.countDown());
            thread.interrupt();
            return thread;
        })) {
            System.out.println("initial " + service.submit(() -> Thread.currentThread().isInterrupted()).get());
            service.execute(() -> { throw new IllegalStateException("failure"); });
            if (!failed.await(3, TimeUnit.SECONDS)) throw new AssertionError("missing handler");
            System.out.println("failed " + threads.get());
            System.out.println(service.submit(() -> "next").get() + " " + threads.get());
        }
        try (ExecutorService service = Executors.newThreadPerTaskExecutor(command -> null)) {
            try {
                service.execute(() -> {});
                throw new AssertionError("no worker");
            } catch (RejectedExecutionException expected) {
                System.out.println("no worker");
            }
        }
    }

    static void stop(ExecutorService service) throws Exception {
        CountDownLatch running = new CountDownLatch(2);
        CountDownLatch gate = new CountDownLatch(1);
        Callable<String> work = () -> {
            running.countDown();
            try {
                gate.await(5, TimeUnit.SECONDS);
                return "missed";
            } catch (InterruptedException e) {
                return "interrupted";
            }
        };
        try (service) {
            Future<String> first = service.submit(work);
            Future<String> second = service.submit(work);
            if (!running.await(2, TimeUnit.SECONDS)) throw new AssertionError("start");
            service.shutdown();
            System.out.println("draining " + service.isShutdown() + "/" + service.isTerminated());
            System.out.println("pending " + service.shutdownNow().size());
            System.out.println(first.get(3, TimeUnit.SECONDS) + "/" + second.get(3, TimeUnit.SECONDS));
            System.out.println("terminated " + service.awaitTermination(3, TimeUnit.SECONDS));
        } finally {
            gate.countDown();
        }
    }

    static void startup() throws Exception {
        Thread used = new Thread();
        used.start();
        used.join();
        try (ExecutorService service = Executors.newThreadPerTaskExecutor(command -> used)) {
            try {
                service.execute(() -> {});
                throw new AssertionError("thread already started");
            } catch (IllegalThreadStateException expected) {
                System.out.println("used");
            }
            service.shutdown();
            Thread.currentThread().interrupt();
            System.out.println(service.awaitTermination(0, TimeUnit.SECONDS) + "/" + Thread.interrupted());
        }
        try (ExecutorService service = Executors.newThreadPerTaskExecutor(command -> new Thread(command) {
            @Override public synchronized void start() { throw new AssertionError("public start"); }
        })) {
            System.out.println(service.submit(() -> "started").get(3, TimeUnit.SECONDS));
        }
        ExecutorService[] holder = new ExecutorService[1];
        holder[0] = Executors.newThreadPerTaskExecutor(command -> {
            holder[0].shutdown();
            return new Thread(command);
        });
        try {
            holder[0].execute(() -> { throw new AssertionError("shutdown"); });
            throw new AssertionError("submitted");
        } catch (RejectedExecutionException expected) {
            System.out.println("factory shutdown " + holder[0].isTerminated());
        }
    }

    public static void main(String[] args) throws Exception {
        startup();
        failure();
        stop(Executors.newThreadPerTaskExecutor(Executors.defaultThreadFactory()));
        stop(Executors.newVirtualThreadPerTaskExecutor());
        check(Executors.newThreadPerTaskExecutor(Executors.defaultThreadFactory()));
        check(Executors.newVirtualThreadPerTaskExecutor());
        try {
            Executors.newThreadPerTaskExecutor(null);
            throw new AssertionError();
        } catch (NullPointerException expected) {
            System.out.println("null");
        }
    }
}
