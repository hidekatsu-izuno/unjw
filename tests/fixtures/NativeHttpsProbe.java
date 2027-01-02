import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;
import javax.net.ssl.SSLSession;

public class NativeHttpsProbe {
    public static void main(String[] args) throws Exception {
        javax.net.ssl.HttpsURLConnection url = (javax.net.ssl.HttpsURLConnection)
                URI.create("https://repo.maven.apache.org/maven2/junit/junit/4.13.2/junit-4.13.2.pom")
                    .toURL().openConnection();
        try {
            if (url.getResponseCode() != 200 || !url.getCipherSuite().startsWith("TLS_") ||
                    url.getServerCertificates().length == 0)
                throw new AssertionError("HTTPS URL connection");
            try (java.io.InputStream input = url.getInputStream()) {
                if (input.read() < 0) throw new AssertionError("empty response");
            }
        } finally {
            url.disconnect();
        }
        javax.net.ssl.SSLParameters only13 = new javax.net.ssl.SSLParameters();
        only13.setProtocols(new String[]{"TLSv1.3"});
        only13.setServerNames(java.util.Collections.singletonList(
                new javax.net.ssl.SNIHostName("repo.maven.apache.org")));
        HttpClient client = HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(20)).build();
        HttpClient restricted = HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(20))
                .sslParameters(only13).build();
        for (HttpClient.Version version : HttpClient.Version.values()) {
            HttpRequest request = HttpRequest.newBuilder(URI.create(
                    "https://repo.maven.apache.org/maven2/junit/junit/4.13.2/junit-4.13.2.pom"))
                    .timeout(Duration.ofSeconds(30)).version(version).GET().build();
            boolean strict = version == HttpClient.Version.HTTP_2;
            HttpResponse<String> response = (strict ? restricted : client).send(request, HttpResponse.BodyHandlers.ofString());
            SSLSession session = response.sslSession().get();
            if (response.statusCode() != 200 || !response.body().contains("<artifactId>junit</artifactId>"))
                throw new AssertionError("Maven Central HTTP status " + response.statusCode());
            if (strict && !"TLSv1.3".equals(session.getProtocol()))
                throw new AssertionError("TLS 1.3 required");
            if (!session.getProtocol().startsWith("TLSv1.") || session.getPeerCertificates().length == 0)
                throw new AssertionError("Missing TLS metadata");
            if (strict && !((javax.net.ssl.ExtendedSSLSession) session).getRequestedServerNames()
                    .equals(only13.getServerNames()))
                throw new AssertionError("TLS server name");
            java.security.cert.X509Certificate leaf =
                    (java.security.cert.X509Certificate) session.getPeerCertificates()[0];
            if (!leaf.getSubjectX500Principal().equals(session.getPeerPrincipal())
                    || session.getLocalCertificates() != null || session.getLocalPrincipal() != null)
                throw new AssertionError("TLS session certificate identity");
            System.out.println(response.version() + " " + session.getProtocol() + " " + session.getCipherSuite());
            if (strict) {
                java.security.KeyStore empty = java.security.KeyStore.getInstance("PKCS12");
                empty.load(null, null);
                javax.net.ssl.TrustManagerFactory trust =
                        javax.net.ssl.TrustManagerFactory.getInstance("PKIX");
                trust.init(empty);
                javax.net.ssl.SSLContext context = javax.net.ssl.SSLContext.getInstance("TLS");
                context.init(null, trust.getTrustManagers(), null);
                HttpClient isolated = HttpClient.newBuilder().sslContext(context)
                        .sslParameters(only13).build();
                try {
                    isolated.send(request, HttpResponse.BodyHandlers.ofString());
                    throw new AssertionError("empty trust store inherited platform trust");
                } catch (java.io.IOException expected) {
                    // This same target was reachable with the platform roots.
                }
            }
        }
    }
}
