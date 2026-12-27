import jakarta.servlet.http.*;
import java.io.IOException;
import java.security.cert.X509Certificate;

public class ServletClientCertProbe extends HttpServlet {
    @Override protected void doGet(HttpServletRequest req, HttpServletResponse res)
            throws IOException {
        var chain = (X509Certificate[]) req.getAttribute("jakarta.servlet.request.X509Certificate");
        var principal = req.getUserPrincipal();
        res.setContentType("text/plain");
        res.getWriter().print(req.getAuthType() + "/" + req.getRemoteUser() + "/"
                + (principal == null ? "-" : principal.getName()) + "/"
                + req.isUserInRole("reader") + "/"
                + (chain == null ? "-" : chain[0].getSubjectX500Principal().getName()));
    }
}
