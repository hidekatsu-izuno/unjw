import java.io.IOException;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import jakarta.servlet.http.HttpServletResponseWrapper;

@WebServlet("/headers")
public class ServletHeaderOctetsProbe extends HttpServlet {
    private static String units(String value) {
        if (value == null) return "null";
        StringBuilder result = new StringBuilder();
        for (int i = 0; i < value.length(); i++) {
            if (i != 0) result.append(',');
            result.append((int) value.charAt(i));
        }
        return result.toString();
    }

    @Override
    protected void doGet(HttpServletRequest request, HttpServletResponse supplied) throws IOException {
        var response = new HttpServletResponseWrapper(supplied);
        response.setContentType("text/plain;charset=US-ASCII");
        response.setHeader("X-Bytes", "caf\u00e9");
        response.addHeader("x-bytes", "\u0080\u00ff");
        response.setHeader("X-Mixed", "before");
        response.addHeader("X-Mixed", "\u20ac");
        response.addHeader("X-Mixed", "after\u00b5");
        response.setHeader("X-Outside", "abc\u65e5");
        response.setHeader("X-Replaced", "\u2603");
        response.setHeader("x-replaced", "\u00f1");
        response.setHeader("X-Whitespace", "one\ttwo");
        response.setHeader("Set-Cookie", "value=\u00e9");
        var out = response.getWriter();
        report(response, out, "before");
        response.flushBuffer();
        report(response, out, "after");
    }

    private static void report(HttpServletResponse response, java.io.PrintWriter out, String phase) {
        out.println(phase);
        out.println("Content-Type listed " + response.getHeaderNames().contains("Content-Type"));
        out.println("X-Outside listed " + response.getHeaderNames().contains("X-Outside"));
        for (String name : new String[] {"cOntent-TyPe", "X-Bytes", "X-Mixed", "X-Outside", "X-Replaced", "X-Whitespace", "Set-Cookie"}) {
            out.print(name + " " + response.containsHeader(name) + " " + units(response.getHeader(name)));
            for (String field : response.getHeaders(name)) {
                out.print(" [" + units(field) + "]");
            }
            out.println();
        }
    }
}
