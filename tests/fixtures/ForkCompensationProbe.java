import java.util.concurrent.*;
import java.util.function.Predicate;

public class ForkCompensationProbe {
    static final class Gate implements Predicate<ForkJoinPool> {
        int calls;
        int mode;
        public boolean test(ForkJoinPool pool) {
            if (pool != ForkJoinTask.getPool()) throw new AssertionError("wrong pool");
            calls++;
            if (mode == 2) throw new IllegalStateException("predicate");
            return mode == 1;
        }
    }

    static final class Block implements ForkJoinPool.ManagedBlocker {
        boolean ready;
        boolean called;
        public boolean isReleasable() { return ready; }
        public boolean block() {
            called = true;
            return true;
        }
    }

    static String attempt(boolean phase, boolean ready) throws Exception {
        Block block = new Block();
        block.ready = ready;
        String result = "ok";
        try {
            if (phase) {
                Phaser phaser = new Phaser(1);
                phaser.awaitAdvanceInterruptibly(ready ? -1 : 0, 50, TimeUnit.MILLISECONDS);
            } else {
                ForkJoinPool.managedBlock(block);
            }
        } catch (TimeoutException e) {
            result = "timeout";
        } catch (RejectedExecutionException e) {
            result = "rejected " + e.getMessage();
        } catch (IllegalStateException e) {
            result = e.getMessage();
        }
        return result + "/" + block.called;
    }

    static String timedGet() throws Exception {
        ForkJoinTask<?> task = ForkJoinTask.adapt(() -> {});
        try {
            task.get(40, TimeUnit.MILLISECONDS);
            throw new AssertionError("unsubmitted task");
        } catch (TimeoutException e) {
            return "timeout";
        } catch (RejectedExecutionException e) {
            return "rejected";
        } catch (IllegalStateException e) {
            return e.getMessage();
        }
    }

    static void run(int minimum, boolean withGate) throws Exception {
        Gate gate = new Gate();
        ForkJoinPool pool = new ForkJoinPool(1, ForkJoinPool.defaultForkJoinWorkerThreadFactory,
                null, false, 1, 1, minimum, withGate ? gate : null, 1, TimeUnit.MINUTES);
        try {
            for (int mode : new int[]{0, 1, 2, 0}) {
                gate.mode = mode;
                gate.calls = 0;
                String results = pool.submit(() -> attempt(false, true) + "," + attempt(true, true)
                        + "," + attempt(false, false) + "," + attempt(true, false)
                        + "," + timedGet()).get(5, TimeUnit.SECONDS);
                System.out.println(minimum + "/" + withGate + "/" + mode + " " + results + "/" + gate.calls);
            }
        } finally {
            pool.shutdownNow();
            if (!pool.awaitTermination(5, TimeUnit.SECONDS)) throw new AssertionError("shutdown");
        }
    }
    static void overlap(int parallelism, int maximum, int minimum) throws Exception {
        Gate gate = new Gate();
        ForkJoinPool pool = new ForkJoinPool(parallelism, ForkJoinPool.defaultForkJoinWorkerThreadFactory,
                null, false, parallelism, maximum, minimum, gate, 1, TimeUnit.MINUTES);
        CountDownLatch released = new CountDownLatch(1);
        CountDownLatch waiting = new CountDownLatch(1);
        try {
            ForkJoinTask<?> first = pool.submit(() -> {
                ForkJoinPool.managedBlock(new ForkJoinPool.ManagedBlocker() {
                    public boolean isReleasable() { return released.getCount() == 0; }
                    public boolean block() throws InterruptedException {
                        waiting.countDown();
                        if (!released.await(2, TimeUnit.SECONDS)) {
                            throw new AssertionError("worker did not progress");
                        }
                        return true;
                    }
                });
                return null;
            });
            if (!waiting.await(3, TimeUnit.SECONDS)) throw new AssertionError("worker did not start");
            String result = pool.submit(() -> {
                try {
                    return attempt(false, false);
                } finally {
                    released.countDown();
                }
            }).get(4, TimeUnit.SECONDS);
            first.get(4, TimeUnit.SECONDS);
            System.out.println("overlap " + parallelism + "/" + maximum + "/" + minimum
                    + " " + result + "/" + gate.calls);
        } finally {
            released.countDown();
            pool.shutdownNow();
            if (!pool.awaitTermination(5, TimeUnit.SECONDS)) throw new AssertionError("shutdown");
        }
    }

    static void localTasks() throws Exception {
        ForkJoinPool pool = new ForkJoinPool(1, ForkJoinPool.defaultForkJoinWorkerThreadFactory,
                null, false, 1, 1, 1, null, 1, TimeUnit.MINUTES);
        try {
            for (int mode = 0; mode < 4; mode++) {
                int operation = mode;
                System.out.println("local " + mode + " " + pool.submit(() -> {
                    Thread owner = Thread.currentThread();
                    ForkJoinTask<String> target = pool.submit(() ->
                            Thread.currentThread() == owner ? "own" : "other");
                    ForkJoinTask<String> newer = pool.submit(() -> "newer");
                    String result;
                    try {
                        if (operation == 0) result = target.get();
                        else if (operation == 1) result = target.get(100, TimeUnit.MILLISECONDS);
                        else if (operation == 2) result = target.get(0, TimeUnit.MILLISECONDS);
                        else result = target.join();
                    } catch (RejectedExecutionException e) {
                        result = "rejected";
                    } catch (TimeoutException e) {
                        result = "timeout";
                    }
                    return result + "/" + newer.join() + "/" + target.join();
                }).get(4, TimeUnit.SECONDS));
            }
            if (legacy()) return;
            System.out.println(pool.submit(() -> {
                try {
                    ForkJoinTask.adapt(() -> {}).quietlyJoin();
                    return "quiet";
                } catch (RejectedExecutionException e) {
                    return "quiet rejected";
                }
            }).get(4, TimeUnit.SECONDS));
        } finally {
            pool.shutdownNow();
            if (!pool.awaitTermination(5, TimeUnit.SECONDS)) throw new AssertionError("shutdown");
        }
    }

    static void reentrantAdvance() throws Exception {
        Phaser phase = new Phaser(1);
        ForkJoinPool pool = new ForkJoinPool(1, ForkJoinPool.defaultForkJoinWorkerThreadFactory,
                null, false, 1, 1, 1, ignored -> {
                    phase.arrive();
                    return true;
                }, 1, TimeUnit.MINUTES);
        try {
            System.out.println(pool.submit(() -> {
                int next = phase.awaitAdvanceInterruptibly(0, 500, TimeUnit.MILLISECONDS);
                Thread.currentThread().interrupt();
                try {
                    phase.awaitAdvanceInterruptibly(next);
                    return "unexpected advance";
                } catch (InterruptedException expected) {
                    return "interrupted " + next + "/" + phase.getPhase();
                }
            }).get(4, TimeUnit.SECONDS));
        } finally {
            phase.forceTermination();
            pool.shutdownNow();
            if (!pool.awaitTermination(5, TimeUnit.SECONDS)) throw new AssertionError("shutdown");
        }
    }

    static boolean legacy() {
        return "11".equals(System.getProperty("java.specification.version"));
    }

    public static void main(String[] args) throws Exception {
        reentrantAdvance();
        localTasks();
        // The 11 reference can spin indefinitely on a saturated rejection.
        // Keep successful compensation and local joins in that comparison.
        if (legacy()) {
            run(0, true);
            overlap(2, 3, 1);
            return;
        }
        run(1, false);
        run(1, true);
        run(0, true);
        overlap(1, 2, 1);
        overlap(2, 2, 1);
        overlap(2, 2, 2);
        overlap(2, 3, 1);
    }
}
