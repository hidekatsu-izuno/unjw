import java.io.*;
import java.net.*;
import java.net.http.*;

public class CoreLibraryHttpProbe {
    public static void main(String[] args) throws Exception {
        int port = Integer.parseInt(args[0]);
        String server = "127.0.0.1:" + port + "/";
        for (boolean streaming : new boolean[]{false, true}) {
            HttpURLConnection c = (HttpURLConnection) URI.create("http://" + server).toURL().openConnection();
            try {
                c.setDoOutput(true);
                if (streaming) c.setFixedLengthStreamingMode(1);
                try (OutputStream out = c.getOutputStream()) {
                    out.write(1);
                }
                try {
                    c.getInputStream();
                    throw new AssertionError("expected 401");
                } catch (IOException failure) {
                    if (streaming && !(failure instanceof HttpRetryException)) throw failure;
                }
                try (InputStream error = c.getErrorStream()) {
                    if (error == null || !"err".equals(new String(error.readAllBytes(), "UTF-8"))) {
                        throw new AssertionError("401 body, streaming=" + streaming);
                    }
                }
            } finally {
                c.disconnect();
            }
        }
        ProxySelector proxy = ProxySelector.of(new InetSocketAddress("127.0.0.1", port));
        try (HttpClient client = HttpClient.newBuilder().proxy(proxy).build()) {
            for (String scheme : new String[]{"http", "https"}) {
                HttpRequest req = HttpRequest.newBuilder(URI.create(scheme + "://" + server)).build();
                HttpResponse<String> r = client.send(req, HttpResponse.BodyHandlers.ofString());
                if (r.statusCode() != 407 || !"err".equals(r.body())) {
                    throw new AssertionError(scheme + " " + r.statusCode() + " " + r.body());
                }
            }
        }
    }
}
