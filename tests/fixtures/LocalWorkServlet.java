import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import java.io.IOException;

@WebServlet("/local")
public final class LocalWorkServlet extends HttpServlet {
    private static final class Entry {
        final int id;
        final String text;

        Entry(int id, String text) {
            this.id = id;
            this.text = text;
        }
    }

    private static String render(int n) {
        int[] values = new int[16384];
        for (int i = 0; i < values.length; i++) values[i] = (i * n) % 32767;
        Entry[] rows = new Entry[100];
        for (int i = 0; i < rows.length; i++) {
            rows[i] = new Entry(i + n, "item-" + values[i * 133]);
        }
        StringBuilder out = new StringBuilder();
        for (Entry e : rows) out.append(e.id).append(',').append(e.text).append('\n');
        return out.toString();
    }

    @Override
    protected void doGet(HttpServletRequest request, HttpServletResponse response) throws IOException {
        int id = Integer.parseInt(request.getParameter("id"));
        response.setContentType("text/plain;charset=UTF-8");
        if (id == 0) {
            StringBuilder large = new StringBuilder(131072);
            for (int i = 0; i < 4096; i++) large.append("0123456789abcdef0123456789abcdef");
            response.getWriter().write(large.toString());
            response.getWriter().println("end");
            return;
        }
        response.getWriter().write(request.getHeader("X-Request") + "|" + request.getRequestURI()
                + "|" + request.getQueryString() + "|" + request.getRemotePort()
                + "|" + request.getLocalPort() + "|" + request.getScheme()
                + "|" + request.isSecure() + "|" + request.getProtocol() + "\n");
        response.getWriter().write(render(id));
    }
}
