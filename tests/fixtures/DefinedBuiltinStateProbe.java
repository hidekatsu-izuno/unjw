import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.lang.management.ManagementFactory;
import java.lang.management.ThreadMXBean;
import java.security.Policy;
import java.util.concurrent.Executors;
import java.util.concurrent.ThreadLocalRandom;
import java.util.Timer;
import java.util.TimerTask;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

@SuppressWarnings("removal")
public final class DefinedBuiltinStateProbe extends ClassLoader {
    public static final ThreadMXBean BEAN = ManagementFactory.getThreadMXBean();
    public static final ThreadLocalRandom RANDOM = ThreadLocalRandom.current();
    public static final Runtime RUNTIME = Runtime.getRuntime();

    public static final Object LOCK = new Object();

    public static final class Reader {
        public static void hooks(Thread cancelled, Thread keep) {
            Runtime runtime = Runtime.getRuntime();
            System.out.println("removed " + runtime.removeShutdownHook(cancelled));
            runtime.addShutdownHook(keep);
        }

        public static void checkLock() {
            System.out.println("before " + Thread.holdsLock(LOCK));
            synchronized (LOCK) {
                System.out.println("nested " + Thread.holdsLock(LOCK));
                checkFromMainImage();
            }
            System.out.println("after " + Thread.holdsLock(LOCK));
        }

        public static Policy visit(Policy replacement) throws Exception {
            Policy before = Policy.getPolicy();
            System.out.println("runtime " + (Runtime.getRuntime() == RUNTIME));
            System.out.println("random " + (ThreadLocalRandom.current() == RANDOM));
            ThreadMXBean bean = ManagementFactory.getThreadMXBean();
            System.out.println("bean " + (bean == BEAN) + ":" + bean.isThreadContentionMonitoringEnabled());
            bean.setThreadContentionMonitoringEnabled(false);
            System.out.println(Executors.defaultThreadFactory().newThread(null).getName());
            try {
                Policy.setPolicy(replacement);
                System.out.println("installed " + (Policy.getPolicy() == replacement));
            } catch (UnsupportedOperationException denied) {
                System.out.println("read-only");
            }
            report(new Timer(true));
            return before;
        }
    }

    public static void checkFromMainImage() {
        System.out.println("callback " + Thread.holdsLock(LOCK));
    }

    public static void report(Timer timer) throws Exception {
        CountDownLatch done = new CountDownLatch(1);
        try {
            timer.schedule(new TimerTask() {
                public void run() {
                    System.out.println(Thread.currentThread().getName());
                    done.countDown();
                }
            }, 0);
            if (!done.await(10, TimeUnit.SECONDS)) throw new AssertionError("timer not scheduled");
        } finally {
            timer.cancel();
        }
    }

    private Class<?> reader() throws Exception {
        try (InputStream in = getResourceAsStream("Reader.bin")) {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] buffer = new byte[4096];
            int n;
            while ((n = in.read(buffer)) != -1) out.write(buffer, 0, n);
            byte[] data = out.toByteArray();
            return defineClass("DefinedBuiltinStateProbe$Reader", data, 0, data.length);
        }
    }

    public static void main(String[] args) throws Exception {
        Policy original = Policy.getPolicy();
        Policy first = new Policy() {};
        Policy second = new Policy() {};
        boolean enabled = BEAN.isThreadContentionMonitoringEnabled();
        boolean supported = false;
        try {
            try {
                Policy.setPolicy(first);
                supported = true;
            } catch (UnsupportedOperationException denied) {
                System.out.println("read-only");
            }
            report(new Timer(true));
            System.out.println(Executors.defaultThreadFactory().newThread(null).getName());
            BEAN.setThreadContentionMonitoringEnabled(true);
            Class<?> reader = new DefinedBuiltinStateProbe().reader();
            Thread cancelled = new Thread(() -> System.out.println("unexpected hook"));
            Thread keep = new Thread(() -> System.out.println("shutdown hook"));
            RUNTIME.addShutdownHook(cancelled);
            reader.getMethod("hooks", Thread.class, Thread.class).invoke(null, cancelled, keep);
            System.out.println("absent " + !RUNTIME.removeShutdownHook(cancelled));
            java.lang.reflect.Method check = reader.getMethod("checkLock");
            synchronized (LOCK) {
                check.invoke(null);
                checkFromMainImage();
            }
            check.invoke(null);
            checkFromMainImage();
            Object prior = reader.getMethod("visit", Policy.class).invoke(null, second);
            System.out.println("contention " + BEAN.isThreadContentionMonitoringEnabled());
            System.out.println(Executors.defaultThreadFactory().newThread(null).getName());
            System.out.println("previous " + (prior == (supported ? first : original)));
            System.out.println("current " + (Policy.getPolicy() == (supported ? second : original)));
            report(new Timer(true));
        } finally {
            BEAN.setThreadContentionMonitoringEnabled(enabled);
            if (supported) Policy.setPolicy(original);
        }
    }
}
