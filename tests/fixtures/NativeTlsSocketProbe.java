import java.net.Socket;
import java.nio.charset.StandardCharsets;
import javax.net.ssl.SSLContext;
import javax.net.ssl.SSLParameters;
import javax.net.ssl.SSLSession;
import javax.net.ssl.SSLSocket;

public class NativeTlsSocketProbe {
    static void exchange(SSLContext context, String protocol) throws Exception {
        String host = "repo.maven.apache.org";
        try (Socket tcp = new Socket(host, 443)) {
            tcp.setSoTimeout(15000);
            try (SSLSocket tls = (SSLSocket) context.getSocketFactory()
                    .createSocket(tcp, host, 443, false)) {
                check(tls, host, protocol);
            }
            if (tcp.isClosed()) throw new AssertionError("autoClose=false");
        }
    }

    static void check(SSLSocket tls, String host, String protocol) throws Exception {
        tls.setSoTimeout(15000);
        SSLParameters options = tls.getSSLParameters();
        options.setEndpointIdentificationAlgorithm("HTTPS");
        options.setProtocols(new String[] { protocol });
        tls.setSSLParameters(options);
        tls.startHandshake();
        SSLSession session = tls.getSession();
        if (!protocol.equals(session.getProtocol()) ||
                !session.getCipherSuite().startsWith("TLS_") ||
                session.getPeerCertificates().length == 0)
            throw new AssertionError("TLS session metadata");
        tls.getOutputStream().write(("HEAD / HTTP/1.1\r\nHost: " + host
                + "\r\nConnection: close\r\n\r\n").getBytes(StandardCharsets.US_ASCII));
        tls.getOutputStream().flush();
        for (byte b : "HTTP/".getBytes(StandardCharsets.US_ASCII))
            if (tls.getInputStream().read() != b) throw new AssertionError("HTTP response");
    }

    static void direct(SSLContext context) throws Exception {
        String host = "repo.maven.apache.org";
        try (SSLSocket tls = (SSLSocket) context.getSocketFactory().createSocket(host, 443)) {
            check(tls, host, "TLSv1.2");
        }
    }

    public static void main(String[] args) throws Exception {
        exchange(SSLContext.getDefault(), "TLSv1.2");
        SSLContext initialized = SSLContext.getInstance("TLS");
        initialized.init(null, null, null);
        exchange(initialized, "TLSv1.2");
        direct(initialized);
        if (!"macOS".equals(args[0])) exchange(initialized, "TLSv1.3");
        java.security.KeyStore empty = java.security.KeyStore.getInstance("PKCS12");
        empty.load(null, null);
        javax.net.ssl.TrustManagerFactory trust = javax.net.ssl.TrustManagerFactory.getInstance("PKIX");
        trust.init(empty);
        initialized.init(null, trust.getTrustManagers(), null);
        try {
            exchange(initialized, "TLSv1.2");
            throw new AssertionError("reinitialized context retained platform trust");
        } catch (javax.net.ssl.SSLException expected) {
            // No trust anchors. The original OS context must no longer be used.
        }
    }
}
