import jakarta.servlet.AsyncContext;
import jakarta.servlet.ServletException;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import java.io.IOException;
import java.io.PrintWriter;
import java.util.Arrays;
import java.util.Collections;
import java.util.Map;

@WebServlet(urlPatterns = "/params/*", asyncSupported = true)
public class ServletParameterProbe extends HttpServlet {
    private static void show(HttpServletRequest request, PrintWriter out) {
        String[] values = request.getParameterValues("item");
        Map<String,String[]> map = request.getParameterMap();
        out.println(request.getDispatcherType() + " " + request.getCharacterEncoding());
        out.println(Collections.list(request.getParameterNames()));
        out.println(map.keySet());
        out.println(Arrays.toString(request.getParameterValues("item")));
        out.println("same " + (map == request.getParameterMap()) + " "
                + (map.get("item") == request.getParameterMap().get("item")));
        out.println("first " + request.getParameter("item"));
        String first = values[0];
        values[0] = "changed";
        out.println("array " + (values == map.get("item")) + " "
                + (values == request.getParameterValues("item")) + " "
                + request.getParameter("item") + " " + map.get("item")[0]);
        values[0] = first;
        out.println("missing " + (request.getParameter("absent") == null) + " "
                + (request.getParameterValues("absent") == null));
    }

    protected void doGet(HttpServletRequest request, HttpServletResponse response) throws IOException {
        response.setContentType("text/plain;charset=UTF-8");
        PrintWriter out = response.getWriter();
        out.println("first " + request.getParameter("item"));
        request.setCharacterEncoding("UTF-8");
        out.println(request.getCharacterEncoding());
        out.println(Arrays.toString(request.getParameterValues("item")));
        out.println(request.getParameterMap().keySet());
        out.println(request.getParameter("z"));
    }

    protected void doPost(HttpServletRequest request, HttpServletResponse response)
            throws IOException, ServletException {
        String path = request.getPathInfo();
        if (path.startsWith("/raw-")) {
            if (path.equals("/raw-latin")) request.setCharacterEncoding("ISO-8859-1");
            if (path.equals("/raw-utf8")) request.setCharacterEncoding("UTF-8");
            String query = "item=café+au+lait&clé=1&item=%C3%A9";
            if (path.equals("/raw-sjis")) {
                request.setCharacterEncoding("Shift_JIS");
                query = "item=日本&名前=1&item=%93%FA%96%7B";
            }
            request.getRequestDispatcher("/params/result?" + query)
                    .forward(request, response);
            return;
        }
        if (path.equals("/utf8")) request.setCharacterEncoding("UTF-8");
        if (path.equals("/latin")) request.setCharacterEncoding("ISO-8859-1");
        if (path.equals("/forward-original") || path.equals("/forward-supplied")) {
            request.setAttribute("mode", path);
            request.getRequestDispatcher("/params/start?second=f&item=forward").forward(request, response);
            return;
        }
        if (path.equals("/start")) {
            Map<String,String[]> forwarded = request.getParameterMap();
            forwarded.get("first")[0] = "shared";
            forwarded.get("item")[0] = "from-forward";
            request.setAttribute("priorFirst", forwarded.get("first"));
            AsyncContext context = "/forward-supplied".equals(request.getAttribute("mode"))
                    ? request.startAsync(request, response) : request.startAsync();
            context.dispatch("/params/result?fourth=d&item=async");
            return;
        }
        if (path.equals("/async")) {
            request.getParameterMap();
            request.startAsync().dispatch("/params/result?second=a&item=async");
            return;
        }
        response.setContentType("text/plain;charset=UTF-8");
        PrintWriter out = response.getWriter();
        if (path.equals("/forward")) {
            request.getRequestDispatcher("/params/result?second=f&item=forward").forward(request, response);
            return;
        }
        String included = (String) request.getAttribute("jakarta.servlet.include.path_info");
        if (path.equals("/shared")) {
            shared(request, response, out, included);
            return;
        }
        if (request.getAttribute("priorFirst") != null) {
            out.println("resumed " + (request.getParameterValues("first") == request.getAttribute("priorFirst"))
                    + " " + request.getParameter("first"));
        }
        try {
            show(request, out);
        } catch (IllegalStateException malformed) {
            out.println("invalid parameters");
            return;
        }
        if (path.equals("/result") || "/nested".equals(included)) return;
        Map<String,String[]> before = request.getParameterMap();
        String target = included == null ? "/params/inner?inner=a&item=%C3%A9&item=two"
                : "/params/nested?item=nested&last=b";
        request.getRequestDispatcher(target).include(request, response);
        out.println("restored " + (before == request.getParameterMap()));
        show(request, out);
    }

    private static void shared(HttpServletRequest request, HttpServletResponse response,
                               PrintWriter out, String included) throws IOException, ServletException {
        Map<String,String[]> map = request.getParameterMap();
        String[] first = map.get("first");
        String[] items = map.get("item");
        if (included == null) {
            first[0] = "outer";
            items[0] = "replacement";
            request.setAttribute("outerFirst", first);
            request.setAttribute("outerItems", items);
            request.getRequestDispatcher("/params/inner?item=new").include(request, response);
            out.println("after " + first[0] + " " + Arrays.toString(items));
            out.println("original " + request.getParameter("first") + " " + request.getParameter("item"));
        } else {
            out.println(included + " " + (first == request.getAttribute("outerFirst")) + " "
                    + (items == request.getAttribute("outerItems")));
            out.println(first[0] + " " + Arrays.toString(items));
            if (included.equals("/inner")) {
                first[0] = "inner";
                items[0] = null;
                request.setAttribute("innerItems", items);
                request.getRequestDispatcher("/params/nested?third=nested").include(request, response);
                request.getRequestDispatcher("/params/unchanged").include(request, response);
                out.println("inner " + first[0] + " " + Arrays.toString(items));
            } else {
                out.println("nested " + (items == request.getAttribute("innerItems")));
                first[0] = "nested";
                items[1] = "changed";
            }
        }
    }
}
