import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

public class ForkPressureProbe {
    static void rounds(int parallelism, int parties, int rounds) throws Exception {
        AtomicInteger rejected = new AtomicInteger();
        ForkJoinPool pool = new ForkJoinPool(parallelism, ForkJoinPool.defaultForkJoinWorkerThreadFactory,
                null, false, parallelism, parties, 1, p -> {
                    rejected.incrementAndGet();
                    return false;
                }, 20, TimeUnit.SECONDS);
        Phaser barrier = new Phaser(parties);
        try {
            int sum = 0;
            for (int round = 0; round < rounds; round++) {
                List<ForkJoinTask<Integer>> tasks = new ArrayList<>();
                for (int index = 0; index < parties; index++) {
                    tasks.add(pool.submit(() -> {
                        int phase = barrier.arrive();
                        return barrier.awaitAdvanceInterruptibly(phase, 4, TimeUnit.SECONDS);
                    }));
                }
                for (ForkJoinTask<Integer> task : tasks) {
                    int phase = task.get(6, TimeUnit.SECONDS);
                    if (phase != round + 1) throw new AssertionError("phase " + phase);
                    sum += phase;
                }
            }
            System.out.println(parallelism + "/" + parties + " " + sum + "/" + rejected.get()
                    + "/" + pool.getParallelism());
        } finally {
            barrier.forceTermination();
            pool.shutdownNow();
            if (!pool.awaitTermination(6, TimeUnit.SECONDS)) throw new AssertionError("shutdown");
        }
    }

    static void localQueue() throws Exception {
        ForkJoinPool pool = new ForkJoinPool(1, ForkJoinPool.defaultForkJoinWorkerThreadFactory,
                null, false, 1, 1, 1, null, 20, TimeUnit.SECONDS);
        try {
            System.out.println(pool.submit(() -> {
                List<ForkJoinTask<Integer>> tasks = new ArrayList<>();
                Thread owner = Thread.currentThread();
                AtomicInteger calls = new AtomicInteger();
                for (int i = 0; i < 256; i++) {
                    int id = i;
                    tasks.add(pool.submit(() -> {
                        if (Thread.currentThread() != owner) throw new AssertionError("worker limit");
                        calls.incrementAndGet();
                        return id;
                    }));
                }
                int sum = 0;
                for (int i = 0; i < tasks.size(); i++) {
                    int id = (i * 73) % tasks.size();
                    int value = tasks.get(id).join();
                    if (id != value) throw new AssertionError("unexpected " + value);
                    sum += value;
                }
                return sum + "/" + calls.get() + "/" + ForkJoinTask.getQueuedTaskCount();
            }).get(10, TimeUnit.SECONDS));
        } finally {
            pool.shutdownNow();
            if (!pool.awaitTermination(6, TimeUnit.SECONDS)) throw new AssertionError("shutdown");
        }
    }

    public static void main(String[] args) throws Exception {
        rounds(1, 4, 12);
        rounds(3, 6, 12);
        localQueue();
    }
}
