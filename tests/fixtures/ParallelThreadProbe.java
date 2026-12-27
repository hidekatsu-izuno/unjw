public final class ParallelThreadProbe extends Thread {
    private static final ThreadLocal<Integer> local = new ThreadLocal<>();
    private static int completed;
    private static volatile boolean ready;
    private final int index;
    private int result;

    private ParallelThreadProbe(int index) {
        this.index = index;
    }

    private static int sum(int count, int factor, int seed) {
        int value = seed;
        for (int i = 0; i < count; i++) value += i * factor;
        return value;
    }

    private static int xor(int count, int seed) {
        int value = seed;
        for (int i = 0; i < count; i++) value ^= i * 17;
        return value;
    }

    private static int product(int count, int seed) {
        int value = seed;
        for (int i = 0; i < count; i++) value *= (i | 1);
        return value;
    }

    private static int sum(int[] data, int seed) {
        int value = seed;
        for (int element : data) value += element;
        return value;
    }

    private static int dot(int[] a, int[] b, int count, int seed, int scale) {
        int value = seed;
        for (int i = 0; i < count; i++) value += a[i] * b[i] * scale + 13;
        return value;
    }

    @Override public void run() {
        local.set(index);
        while (!ready) Thread.yield();
        int total = sum((1 << 20) + index, index * 7, index);
        if (local.get() != index || Thread.currentThread() != this) throw new AssertionError();
        total = xor((1 << 20) + index, total);
        total = product((1 << 20) + index, total);
        int[] data = new int[1 << 19];
        data[0] = total;
        data[data.length - 1] = index;
        int subtotal = sum(data, index);
        // Cover both aliasing and distinct right operands after suspension.
        int[] right = data;
        if ((index & 1) == 0) {
            right = new int[data.length];
            right[0] = -index;
            right[right.length - 1] = Integer.MAX_VALUE;
        }
        result = dot(data, right, data.length, subtotal, index);
        if (local.get() != index || Thread.currentThread() != this) throw new AssertionError();
        synchronized (ParallelThreadProbe.class) {
            completed++;
        }
    }

    public static void main(String[] args) throws InterruptedException {
        ParallelThreadProbe[] tasks = new ParallelThreadProbe[8];
        for (int i = 0; i < tasks.length; i++) {
            tasks[i] = new ParallelThreadProbe(i+1);
            tasks[i].start();
        }
        ready = true;
        for (ParallelThreadProbe task : tasks) {
            task.join();
            System.out.println(task.result);
        }
        System.out.println(completed);
    }
}
