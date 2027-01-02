import jakarta.servlet.http.*;
import java.io.IOException;
import java.security.cert.X509Certificate;

public class ServletClientCertProbe extends HttpServlet {
    @Override protected void doGet(HttpServletRequest req, HttpServletResponse res)
            throws IOException {
        var chain = (X509Certificate[]) req.getAttribute("jakarta.servlet.request.X509Certificate");
        if (chain != null && "/metadata".equals(req.getRequestURI())) {
            try {
                var cert = chain[0];
                var copy = (X509Certificate) java.security.cert.CertificateFactory.getInstance("X.509")
                        .generateCertificate(new java.io.ByteArrayInputStream(cert.getEncoded()));
                if (!cert.equals(copy) || !copy.equals(cert) || cert.hashCode() != copy.hashCode()
                        || !cert.getSubjectX500Principal().equals(copy.getSubjectX500Principal())
                        || !cert.getIssuerX500Principal().equals(copy.getIssuerX500Principal())
                        || !java.util.Arrays.equals(cert.getSignature(), copy.getSignature())
                        || !java.util.Arrays.equals(cert.getTBSCertificate(), copy.getTBSCertificate())
                        || cert.getVersion() != copy.getVersion()
                        || !cert.getSerialNumber().equals(copy.getSerialNumber())
                        || !cert.getNotBefore().equals(copy.getNotBefore())
                        || !cert.getNotAfter().equals(copy.getNotAfter())
                        || !cert.getSigAlgOID().equals(copy.getSigAlgOID())
                        || !cert.getKeyUsage()[0] || cert.getBasicConstraints() != -1) {
                    throw new IOException("inconsistent client certificate");
                }
                res.getWriter().print("ok");
                return;
            } catch (java.security.cert.CertificateException error) {
                throw new IOException(error);
            }
        }
        var principal = req.getUserPrincipal();
        res.setContentType("text/plain");
        res.getWriter().print(req.getAuthType() + "/" + req.getRemoteUser() + "/"
                + (principal == null ? "-" : principal.getName()) + "/"
                + req.isUserInRole("reader") + "/"
                + (chain == null ? "-" : chain[0].getSubjectX500Principal().getName()));
    }
}
