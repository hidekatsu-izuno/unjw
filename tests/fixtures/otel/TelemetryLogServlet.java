import io.opentelemetry.api.GlobalOpenTelemetry;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import java.io.IOException;

@WebServlet("/local")
public final class TelemetryLogServlet extends HttpServlet {
    @Override
    protected void doGet(HttpServletRequest request, HttpServletResponse response) throws IOException {
        GlobalOpenTelemetry.get().getLogsBridge().get("web").logRecordBuilder()
                .setBody("request").setAttribute("id", request.getParameter("id")).emit();
        response.getWriter().println(request.getHeader("X-Request"));
    }
}
