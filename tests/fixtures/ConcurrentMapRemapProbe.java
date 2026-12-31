import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

public final class ConcurrentMapRemapProbe {
    static void await(CountDownLatch latch) {
        try {
            if (!latch.await(10, TimeUnit.SECONDS)) throw new AssertionError("timeout");
        } catch (InterruptedException e) {
            throw new AssertionError(e);
        }
    }

    static void check(int operation) throws Exception {
        ConcurrentHashMap<Integer, Integer> map = new ConcurrentHashMap<>(16);
        map.put(2, 20);
        CountDownLatch entered = new CountDownLatch(1);
        CountDownLatch started = new CountDownLatch(1);
        CountDownLatch finished = new CountDownLatch(1);
        Throwable[] failure = {null};
        Thread other = new Thread(() -> {
            try {
                await(entered);
                // Reads remain available while a computation is in progress.
                if (map.get(1) != null || map.get(2) != 20) throw new AssertionError("read");
                started.countDown();
                switch (operation) {
                    case 0: map.put(2, 30); break;
                    case 1: map.compute(2, (k, v) -> v + 10); break;
                    case 2: map.put(1, 30); break;
                    case 3: map.computeIfAbsent(1, k -> { throw new AssertionError("duplicate"); }); break;
                    case 4: map.merge(1, 20, Integer::sum); break;
                    case 5: map.remove(1); break;
                    case 6: map.computeIfPresent(1, (k, v) -> v + 20); break;
                    case 7: map.putIfAbsent(1, 30); break;
                    case 8: map.clear(); break;
                    case 9: map.computeIfAbsent(1, k -> 30); break;
                    default: throw new AssertionError();
                }
            } catch (Throwable e) {
                failure[0] = e;
            } finally {
                finished.countDown();
            }
        });
        other.setDaemon(true);
        other.start();
        try {
            map.computeIfAbsent(1, k -> {
                entered.countDown();
                await(started);
                if (operation < 2) await(finished);
                else for (int i = 0; i < 8; i++) Thread.yield();
                if (operation == 9) throw new IllegalArgumentException("expected");
                return 10;
            });
        } catch (IllegalArgumentException e) {
            if (operation != 9) throw e;
        }
        await(finished);
        other.join();
        if (failure[0] != null) throw new AssertionError(failure[0]);
        System.out.println(operation + " " + map.get(1) + " " + map.get(2) + " " + map.size());
    }

    static void overlap() throws Exception {
        ConcurrentHashMap<Integer, Integer> map = new ConcurrentHashMap<>();
        map.put(1, 10);
        CountDownLatch entered = new CountDownLatch(1);
        CountDownLatch second = new CountDownLatch(1);
        CountDownLatch release = new CountDownLatch(1);
        Thread other = new Thread(() -> {
            await(entered);
            map.compute(2, (k, v) -> {
                second.countDown();
                await(release);
                return 20;
            });
        });
        other.setDaemon(true);
        other.start();
        map.compute(1, (k, v) -> {
            entered.countDown();
            await(second);
            return v + 1;
        });
        // The first reservation ends while the second is still active.
        map.merge(1, 1, Integer::sum);
        release.countDown();
        other.join();
        if (map.get(1) != 12 || map.get(2) != 20) throw new AssertionError("overlap");
        System.out.println("overlap ok");
    }

    static void resize(boolean remove) throws Exception {
        ConcurrentHashMap<Integer, Integer> map = new ConcurrentHashMap<>(2);
        map.put(1, 10);
        CountDownLatch entered = new CountDownLatch(1);
        CountDownLatch started = new CountDownLatch(1);
        Thread writer = new Thread(() -> {
            await(entered);
            started.countDown();
            for (int i = 2; i <= 128; i++) map.put(i, i);
        });
        writer.setDaemon(true);
        writer.start();
        map.compute(1, (k, v) -> {
            entered.countDown();
            await(started);
            // OpenJDK may wait for the computation during table transfer.
            for (int i = 0; i < 128; i++) Thread.yield();
            return remove ? null : v + 1;
        });
        writer.join();
        if (map.size() != (remove ? 127 : 128) || map.get(128) != 128)
            throw new AssertionError("resize");
        System.out.println("resize " + map.get(1));
    }

    static void unchanged() {
        ConcurrentHashMap<Integer, Integer> map = new ConcurrentHashMap<>();
        map.put(2, 5);
        map.compute(1, (key, old) -> {
            if (map.putIfAbsent(2, 8) != 5
                    || map.computeIfAbsent(2, i -> { throw new AssertionError(); }) != 5
                    || map.computeIfPresent(3, (i, x) -> { throw new AssertionError(); }) != null
                    || map.remove(3) != null || map.replace(3, 1) != null
                    || map.remove(2, 6) || map.replace(2, 6, 8)) throw new AssertionError();
            return 10;
        });
        System.out.println("unchanged " + map.get(1) + " " + map.get(2));
    }

    public static void main(String[] args) throws Exception {
        for (int i = 0; i < 10; i++) check(i);
        unchanged();
        overlap();
        resize(false);
        resize(true);
    }
}
