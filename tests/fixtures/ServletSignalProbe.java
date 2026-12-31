import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import java.io.IOException;
import sun.misc.Signal;
import sun.misc.SignalHandler;

public final class ServletSignalProbe extends HttpServlet {
    private final SignalHandler handler = signal -> {};

    @Override protected void doGet(HttpServletRequest request, HttpServletResponse response)
            throws IOException {
        for (String name : new String[]{"USR1", "USR2", "TERM", "INT"}) {
            Signal signal = new Signal(name);
            Signal.handle(signal, handler);
            if (Signal.handle(signal, handler) != handler) throw new AssertionError(name);
        }
        response.getWriter().print("guest");
    }
}
