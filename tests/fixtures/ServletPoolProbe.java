import jakarta.servlet.ServletContextEvent;
import jakarta.servlet.ServletContextListener;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import java.io.IOException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;

public final class ServletPoolProbe extends HttpServlet implements ServletContextListener {
    private static ExecutorService pool;
    private static Thread worker;
    private static Future<Integer> background;
    private static int count;

    @Override public void contextInitialized(ServletContextEvent event) {
        pool = Executors.newFixedThreadPool(1);
        Thread owner = Thread.currentThread();
        try {
            worker = pool.submit(() -> Thread.currentThread()).get(10, TimeUnit.SECONDS);
            if (worker == owner || !worker.isAlive()) throw new AssertionError("worker");
            System.out.println("pool-probe started");
            background = pool.submit(() -> {
                Thread.sleep(100);
                System.out.println("pool-probe idle");
                return ++count;
            });
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    @Override protected void doGet(HttpServletRequest req, HttpServletResponse res) throws IOException {
        try {
            int first = background.get(10, TimeUnit.SECONDS);
            Future<Integer> task = pool.submit(() -> {
                if (Thread.currentThread() != worker) throw new AssertionError("worker changed");
                return ++count;
            });
            res.getWriter().print(first + "/" + task.get(10, TimeUnit.SECONDS));
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    @Override public void contextDestroyed(ServletContextEvent event) {
        pool.shutdown();
        try {
            if (!pool.awaitTermination(10, TimeUnit.SECONDS)) throw new AssertionError("shutdown");
            worker.join(10000);
            if (worker.isAlive()) throw new AssertionError("still alive");
            System.out.println("pool-probe stopped");
        } catch (InterruptedException e) {
            throw new IllegalStateException(e);
        }
    }
}
