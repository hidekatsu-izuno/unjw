import java.util.concurrent.Callable;
import java.util.concurrent.ForkJoinPool;
import java.util.concurrent.ForkJoinTask;

public class ForkJoinExceptionProbe {
    public static final class WithCause extends RuntimeException {
        public WithCause(Throwable cause) { super(cause); }
    }

    public static final class NoCopy extends RuntimeException {
        public NoCopy(String message) { super(message); }
    }

    private static void check(ForkJoinPool pool, RuntimeException failure) {
        ForkJoinTask<Object> task = ForkJoinTask.adapt((Callable<Object>) () -> { throw failure; });
        try {
            if (pool == null) task.invoke();
            else pool.invoke(task);
            throw new AssertionError();
        } catch (RuntimeException ex) {
            System.out.println((ex.getClass() == failure.getClass()) + " " +
                (ex == failure) + " " + (ex.getCause() == failure));
        }
    }

    public static void main(String[] args) {
        ForkJoinPool pool = new ForkJoinPool(1);
        try {
            check(null, new ArithmeticException());
            check(pool, new ArithmeticException());
            check(pool, new WithCause(null));
            check(pool, new NoCopy("original"));
        } finally {
            pool.shutdownNow();
        }
    }
}
