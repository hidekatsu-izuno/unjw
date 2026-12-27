import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import java.io.IOException;

@WebServlet("/total")
public final class IndependentServlet extends HttpServlet {
    private static int started;
    private volatile int finished;

    private static int total(int n, int scale, int seed) {
        int sum = seed;
        for (int i = 0; i < n; ++i) sum += i * scale;
        return sum;
    }

    @Override
    protected void doGet(HttpServletRequest request, HttpServletResponse response) throws IOException {
        int scale = Integer.parseInt(request.getParameter("scale"));
        if (scale == 0) {
            response.getWriter().write(Integer.toString(started * 1000 + finished));
            return;
        }
        started++;
        int n = (scale & 1) == 0 ? 1 << 22 : 1 << 24;
        int value = total(n, scale, scale);
        finished++;
        response.getWriter().write(Integer.toString(value));
    }
}
