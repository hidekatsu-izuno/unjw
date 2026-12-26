import java.lang.management.ManagementFactory;
import java.lang.management.ThreadMXBean;
import java.lang.reflect.Method;
import java.util.concurrent.CountDownLatch;

public final class ThreadCpuTimeProbe {
    private static final ThreadMXBean BEAN = ManagementFactory.getThreadMXBean();
    private static volatile int sink;

    private static void burn() {
        sink = scramble(277, 24);
    }

    private static int scramble(int value, int depth) {
        if (depth != 0) {
            return scramble(scramble(value, depth - 1), depth - 1);
        }
        value ^= value << 13;
        value ^= value >>> 17;
        return value ^ (value << 5);
    }

    private static void badId(long id, boolean user) {
        try {
            long time = user ? BEAN.getThreadUserTime(id) : BEAN.getThreadCpuTime(id);
            System.out.println("invalid|" + time);
        } catch (IllegalArgumentException failure) {
            System.out.println("invalid|" + failure.getClass().getName() + "|" + failure.getMessage());
        }
    }

    private static void virtualSample() throws Exception {
        try {
            Method start = Thread.class.getMethod("startVirtualThread", Runnable.class);
            Runnable sample = () -> {
                long id = Thread.currentThread().getId();
                System.out.println("virtual|" + BEAN.getCurrentThreadCpuTime() + "|" + BEAN.getCurrentThreadUserTime()
                        + "|" + BEAN.getThreadCpuTime(id) + "|" + BEAN.getThreadUserTime(id));
            };
            Thread thread = (Thread) start.invoke(null, sample);
            thread.join();
        } catch (NoSuchMethodException absent) {
            System.out.println("virtual|unavailable");
        }
    }

    public static int currentCpuAdvances() {
        long before = BEAN.getCurrentThreadCpuTime();
        burn();
        return BEAN.getCurrentThreadCpuTime() > before ? 1 : 0;
    }

    public static void main(String[] arguments) throws Exception {
        if (arguments.length != 0) {
            System.out.println(currentCpuAdvances());
            return;
        }
        long mainId = Thread.currentThread().getId();
        System.out.println("supported|" + BEAN.isThreadCpuTimeSupported() + "|"
                + BEAN.isCurrentThreadCpuTimeSupported() + "|" + BEAN.isThreadCpuTimeEnabled());
        long userBefore = BEAN.getCurrentThreadUserTime();
        long cpuBefore = BEAN.getCurrentThreadCpuTime();
        burn();
        long userAfter = BEAN.getCurrentThreadUserTime();
        long cpuAfter = BEAN.getCurrentThreadCpuTime();
        System.out.println("main|" + (cpuAfter > cpuBefore) + "|" + (userAfter > userBefore)
                + "|" + (cpuAfter >= userAfter) + "|" + (BEAN.getThreadCpuTime(mainId) >= cpuAfter)
                + "|" + (BEAN.getThreadUserTime(mainId) >= userAfter));
        System.out.println("methods|" + ThreadMXBean.class.getMethod("getThreadCpuTime", long.class)
                .getReturnType().getName() + "|" + ThreadMXBean.class.getMethod("getCurrentThreadUserTime")
                .getReturnType().getName());
        badId(0, false);
        badId(-1, true);
        System.out.println("missing|" + BEAN.getThreadCpuTime(Long.MAX_VALUE) + "|"
                + BEAN.getThreadUserTime(Long.MAX_VALUE));

        CountDownLatch ready = new CountDownLatch(1);
        CountDownLatch release = new CountDownLatch(1);
        Thread worker = new Thread(() -> {
            burn();
            System.out.println("worker|" + (BEAN.getCurrentThreadCpuTime() > 0)
                    + "|" + (BEAN.getCurrentThreadUserTime() > 0));
            ready.countDown();
            try {
                release.await();
            } catch (InterruptedException failure) {
                throw new AssertionError(failure);
            }
        });
        long workerId = worker.getId();
        System.out.println("new|" + BEAN.getThreadCpuTime(workerId) + "|" + BEAN.getThreadUserTime(workerId));
        worker.start();
        ready.await();
        while (worker.getState() != Thread.State.WAITING) {
            Thread.yield();
        }
        Thread.sleep(20);
        long workerCpu = BEAN.getThreadCpuTime(workerId);
        long workerUser = BEAN.getThreadUserTime(workerId);
        long active = BEAN.getThreadCpuTime(mainId);
        burn();
        System.out.println("active|" + (BEAN.getThreadCpuTime(mainId) > active));
        System.out.println("waiting|" + (workerCpu > 0) + "|" + (workerUser > 0) + "|" + (workerCpu >= workerUser)
                + "|" + (BEAN.getThreadCpuTime(workerId) == workerCpu)
                + "|" + (BEAN.getThreadUserTime(workerId) == workerUser));

        BEAN.setThreadCpuTimeEnabled(false);
        System.out.println("disabled|" + BEAN.isThreadCpuTimeEnabled() + "|" + BEAN.getCurrentThreadCpuTime()
                + "|" + BEAN.getCurrentThreadUserTime() + "|" + BEAN.getThreadCpuTime(workerId)
                + "|" + BEAN.getThreadUserTime(workerId));
        badId(0, true);
        BEAN.setThreadCpuTimeEnabled(true);
        System.out.println("enabled|" + BEAN.isThreadCpuTimeEnabled() + "|" + (BEAN.getThreadCpuTime(mainId) >= cpuAfter)
                + "|" + (BEAN.getThreadCpuTime(workerId) == workerCpu));
        release.countDown();
        worker.join();
        System.out.println("terminated|" + BEAN.getThreadCpuTime(workerId) + "|" + BEAN.getThreadUserTime(workerId));
        virtualSample();
    }
}
