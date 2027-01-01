import java.lang.reflect.InvocationTargetException;
import javax.swing.SwingUtilities;
public class SwingWait {
    static String log = "";
    static void record(String what) {
        log += what + SwingUtilities.isEventDispatchThread() + " ";
    }
    static void nested() {
        record("wait");
        try {
            SwingUtilities.invokeAndWait(() -> record("unexpected"));
        } catch (Error e) {
            record("nested");
        } catch (Exception unexpected) {
            throw new AssertionError(unexpected);
        }
    }
    public static void main(String[] args) throws Exception {
        record("main");
        SwingUtilities.invokeLater(() -> record("deferred"));
        SwingUtilities.invokeAndWait(SwingWait::nested);
        record("after");
        try {
            SwingUtilities.invokeAndWait(() -> { throw new IllegalArgumentException("task"); });
        } catch (InvocationTargetException e) {
            record(e.getCause().getMessage());
        }
        SwingUtilities.invokeAndWait(() -> record("again"));
        System.out.println(log);
    }
}
