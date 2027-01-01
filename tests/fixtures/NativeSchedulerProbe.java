public final class NativeSchedulerProbe {
    private static volatile int value;

    public static void main(String[] args) throws Exception {
        Thread parent = Thread.currentThread();
        Thread worker = new Thread(() -> {
            Thread self = Thread.currentThread();
            if (self == parent) throw new AssertionError("worker identity");
            try {
                Thread.sleep(5);
            } catch (InterruptedException e) {
                throw new AssertionError(e);
            }
            if (Thread.currentThread() != self) throw new AssertionError("resumed worker");
            value++;
        });
        worker.start();
        worker.join();
        if (value != 1 || worker.isAlive() || Thread.currentThread() != parent)
            throw new AssertionError("join did not restore the parent");
        System.out.println("PASS NativeSchedulerProbe");
    }
}
