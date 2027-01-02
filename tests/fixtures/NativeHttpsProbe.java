import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;
import javax.net.ssl.SSLSession;

public class NativeHttpsProbe {
    public static void main(String[] args) throws Exception {
        HttpClient client = HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(20)).build();
        for (HttpClient.Version version : HttpClient.Version.values()) {
            HttpRequest request = HttpRequest.newBuilder(URI.create(
                    "https://repo.maven.apache.org/maven2/junit/junit/4.13.2/junit-4.13.2.pom"))
                    .timeout(Duration.ofSeconds(30)).version(version).GET().build();
            HttpResponse<String> response = client.send(request, HttpResponse.BodyHandlers.ofString());
            SSLSession session = response.sslSession().get();
            if (response.statusCode() != 200 || !response.body().contains("<artifactId>junit</artifactId>"))
                throw new AssertionError("Maven Central HTTP status " + response.statusCode());
            if (!session.getProtocol().startsWith("TLSv1.") || session.getPeerCertificates().length == 0)
                throw new AssertionError("Missing TLS metadata");
            System.out.println(response.version() + " " + session.getProtocol() + " " + session.getCipherSuite());
        }
    }
}
