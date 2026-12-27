import java.io.IOException;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

@WebServlet("/fixed-length/*")
public class ServletFixedLengthProbe extends HttpServlet {
    @Override
    protected void doHead(HttpServletRequest request, HttpServletResponse response) throws IOException {
        doGet(request, response);
    }

    @Override
    protected void doGet(HttpServletRequest request, HttpServletResponse response) throws IOException {
        String mode = request.getPathInfo();
        if (!mode.equals("/automatic")) response.setContentLengthLong(7);
        if (mode.equals("/no-content")) response.setStatus(204);
        if (mode.equals("/piecewise")) {
            response.setCharacterEncoding("UTF-8");
            var writer = response.getWriter();
            writer.write("ab");
            writer.write("\u00e9");
            writer.write("cdef");
            writer.write("ignored");
            return;
        }
        if (mode.equals("/short-writer")) {
            response.setCharacterEncoding("UTF-8");
            response.getWriter().write("\u00e9\u20ac");
            return;
        }
        if (mode.equals("/short-empty")) return;
        var out = response.getOutputStream();
        if (mode.equals("/overflow")) out.print("12345678");
        else if (mode.equals("/exact") || mode.equals("/automatic")) out.print("1234567");
        else out.print("part");
        if (mode.equals("/short-flush")) response.flushBuffer();
        if (mode.equals("/short-close")) out.close();
    }
}
