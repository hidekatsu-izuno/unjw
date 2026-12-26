public class RuntimeShutdownProbe {
    static volatile boolean foregroundFinished;
    static volatile boolean firstHookFinished;

    private static final class Hook extends Thread {
        Hook() {
            super("primary hook");
            setDaemon(true);
        }

        @Override public void run() {
            Runtime runtime = Runtime.getRuntime();
            System.out.println("primary " + (Thread.currentThread() == this) + " " + isDaemon()
                    + " " + foregroundFinished);
            try {
                runtime.addShutdownHook(new Thread());
            } catch (IllegalStateException expected) {
                System.out.println("closed add " + expected.getMessage());
            }
            try {
                runtime.removeShutdownHook(null);
            } catch (IllegalStateException expected) {
                System.out.println("closed remove " + expected.getMessage());
            }
            firstHookFinished = true;
        }
    }

    private int calls;

    public void record() {
        System.out.println(Thread.currentThread().getName() + " " + ++calls);
    }

    // Non-final callbacks must resolve their captured receiver in this JAR.
    private void register(boolean subclass) {
        Thread hook = subclass ? new Thread("subclass") {
            @Override public void run() {
                record();
            }
        } : new Thread(new Runnable() {
            @Override public void run() {
                record();
            }
        }, "runnable");
        Runtime.getRuntime().addShutdownHook(hook);
    }

    public static void main(String[] args) throws InterruptedException {
        String mode = args[0];
        if (mode.equals("subclass") || mode.equals("runnable")) {
            new RuntimeShutdownProbe().register(mode.equals("subclass"));
            return;
        }
        Runtime runtime = Runtime.getRuntime();
        System.out.println("singleton " + (runtime == Runtime.getRuntime()));
        Hook primary = new Hook();
        Thread secondary = new Thread(() -> {
            while (!firstHookFinished) {
                try {
                    Thread.sleep(1);
                } catch (InterruptedException expected) {
                    throw new AssertionError(expected);
                }
            }
            System.out.println("secondary " + Thread.currentThread().getName());
        }, "secondary hook");
        runtime.addShutdownHook(primary);
        runtime.addShutdownHook(secondary);
        if (mode.equals("plain")) {
            System.out.println("main complete");
            return;
        }

        try {
            runtime.addShutdownHook(primary);
        } catch (IllegalArgumentException expected) {
            System.out.println("duplicate " + expected.getMessage());
        }
        try {
            runtime.addShutdownHook(Thread.currentThread());
        } catch (IllegalArgumentException expected) {
            System.out.println("live " + expected.getMessage());
        }
        try {
            runtime.addShutdownHook(null);
        } catch (NullPointerException expected) {
            System.out.println("null add");
        }
        try {
            runtime.removeShutdownHook(null);
        } catch (NullPointerException expected) {
            System.out.println("null remove");
        }
        Thread[] removed = new Thread[9];
        for (int i = 0; i < removed.length; i++) {
            removed[i] = new Thread(() -> System.out.println("unexpected removed hook"));
            runtime.addShutdownHook(removed[i]);
        }
        boolean allRemoved = true;
        for (Thread thread : removed) {
            allRemoved &= runtime.removeShutdownHook(thread) && !runtime.removeShutdownHook(thread);
        }
        System.out.println("removed " + allRemoved);
        Thread finished = new Thread(() -> {});
        finished.start();
        finished.join();
        runtime.addShutdownHook(finished);
        System.out.println("terminated removable " + runtime.removeShutdownHook(finished));

        if (mode.equals("normal")) {
            new Thread(() -> {
                try {
                    Thread.sleep(5);
                } catch (InterruptedException expected) {
                    throw new AssertionError(expected);
                }
                foregroundFinished = true;
                System.out.println("foreground done");
            }).start();
            return;
        }
        if (mode.equals("uncaught")) {
            throw new IllegalStateException("uncaught main");
        }
        if (mode.equals("worker")) {
            Thread exiting = new Thread(() -> {
                System.out.println("worker exit");
                System.exit(13);
                System.out.println("unexpected worker continuation");
            });
            exiting.start();
            exiting.join();
            System.out.println("unexpected main continuation");
            return;
        }

        // These exit modes must terminate without waiting for this regular thread.
        new Thread(() -> {
            try {
                Thread.sleep(20000);
            } catch (InterruptedException expected) {
                throw new AssertionError(expected);
            }
            System.out.println("unexpected foreground completion");
        }).start();
        System.out.println("before " + mode);
        try {
            if (mode.equals("halt")) runtime.halt(8);
            if (mode.equals("runtime")) runtime.exit(9);
            System.exit(mode.equals("zero") ? 0 : 7);
        } finally {
            System.out.println("unexpected finally");
        }
    }
}
