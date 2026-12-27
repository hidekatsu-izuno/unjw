import io.opentelemetry.context.Context;
import io.opentelemetry.context.ContextKey;
import io.opentelemetry.context.Scope;
import java.util.ArrayDeque;
import java.util.Arrays;
import java.util.concurrent.Callable;
import java.util.concurrent.Executor;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.TimeUnit;

public final class TelemetryExecutorProbe {
    private static final ContextKey<String> KEY = ContextKey.named("executor");

    private static void print() {
        System.out.println(Context.current().get(KEY));
    }

    @SuppressWarnings({"unchecked", "rawtypes"})
    private static void services() throws Exception {
        ScheduledExecutorService pool = Executors.newSingleThreadScheduledExecutor();
        try {
            Context fixed = Context.root().with(KEY, "fixed");
            ScheduledExecutorService bound = fixed.wrap(pool);
            ScheduledExecutorService dynamic = Context.taskWrapping(pool);
            ExecutorService service = dynamic;
            System.out.println("reuse:" + (bound == Context.root().wrap(bound))
                    + ":" + (dynamic == Context.taskWrapping(service)));
            Callable<String> task = () -> Context.current().get(KEY);
            try (Scope scope = Context.root().with(KEY, "submitted").makeCurrent()) {
                System.out.println(bound.submit(task).get());
                System.out.println(service.submit(task).get());
                System.out.println(dynamic.schedule(task, 0, TimeUnit.MILLISECONDS).get());
                System.out.println(bound.invokeAll(Arrays.asList(task, task)).get(1).get());
                System.out.println(service.invokeAny(Arrays.asList(task, task)));
                for (ScheduledExecutorService executor : new ScheduledExecutorService[]{bound, dynamic}) {
                    // Stop after the first tick without a timing-dependent cancellation.
                    try {
                        executor.scheduleAtFixedRate(() -> {
                            print();
                            throw new IllegalStateException();
                        }, 0, 1, TimeUnit.DAYS).get();
                    } catch (java.util.concurrent.ExecutionException e) {
                        System.out.println(e.getCause().getClass().getSimpleName());
                    }
                }
            }
            System.out.println(pool.submit(task).get());
            try {
                bound.invokeAll((java.util.Collection) Arrays.asList(task, "invalid"));
                throw new AssertionError("accepted a non-Callable task");
            } catch (ClassCastException expected) {
                System.out.println("invalid task");
            }
            service.shutdown();
            System.out.println("shutdown:" + bound.isShutdown());
        } finally {
            pool.shutdownNow();
        }
    }

    public static void main(String[] args) throws Exception {
        ArrayDeque<Runnable> tasks = new ArrayDeque<>();
        Executor queue = tasks::add;
        Executor fixed = Context.root().with(KEY, "fixed").wrap(queue);
        Executor dynamic = Context.taskWrapping(queue);
        for (String label : new String[]{"first", "second"}) {
            try (Scope scope = Context.root().with(KEY, label).makeCurrent()) {
                fixed.execute(TelemetryExecutorProbe::print);
                dynamic.execute(TelemetryExecutorProbe::print);
            }
        }
        try (Scope scope = Context.root().with(KEY, "worker").makeCurrent()) {
            while (!tasks.isEmpty()) {
                tasks.remove().run();
                print();
            }
        }
        print();
        services();
        for (Executor executor : new Executor[]{fixed, dynamic}) {
            try {
                executor.execute(null);
            } catch (NullPointerException expected) {
                System.out.println("null:" + expected.getMessage());
            }
        }
    }
}
