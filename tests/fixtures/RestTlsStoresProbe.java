import jakarta.ws.rs.ProcessingException;
import jakarta.ws.rs.client.Client;
import jakarta.ws.rs.client.ClientBuilder;
import jakarta.ws.rs.client.Entity;
import java.security.KeyStore;
import java.util.Arrays;
import javax.net.ssl.SSLContext;

public class RestTlsStoresProbe {
    static KeyStore store(String name) throws Exception {
        KeyStore store = KeyStore.getInstance("PKCS12");
        try (java.io.InputStream data = RestTlsStoresProbe.class.getResourceAsStream("/" + name + ".p12")) {
            store.load(data, "unjw-fixture".toCharArray());
        }
        return store;
    }

    static void request(ClientBuilder builder, String uri, boolean allowed) {
        try (Client client = builder.build()) {
            String result = client.target(uri).request().get(String.class);
            if (!allowed || !"verified".equals(result)) throw new AssertionError(result);
        } catch (ProcessingException error) {
            if (allowed) throw error;
        }
    }

    public static void main(String[] args) throws Exception {
        KeyStore keys = store("client");
        KeyStore peers = store("trust");
        ClientBuilder builder = ClientBuilder.newBuilder().trustStore(peers);
        request(builder, args[0], false);
        char[] password = "unjw-fixture".toCharArray();
        builder.keyStore(keys, password);
        Arrays.fill(password, (char) 0);
        request(builder, args[0], true);
        SSLContext configured;
        try (Client client = builder.build()) {
            configured = client.getSslContext();
        }
        SSLContext defaults = SSLContext.getDefault();
        builder.sslContext(defaults);
        try (Client client = builder.build()) {
            if (client.getSslContext() != defaults) throw new AssertionError("context");
        }
        request(builder, args[0], false);
        builder.trustStore(peers);
        request(builder, args[0], false);
        request(ClientBuilder.newBuilder().sslContext(configured), args[0], true);
        try (Client client = ClientBuilder.newBuilder().sslContext(configured).build()) {
            String result = client.target(args[0]).request().post(Entity.text("upload"), String.class);
            if (!"verified".equals(result)) throw new AssertionError("POST " + result);
        }
        KeyStore empty = KeyStore.getInstance("PKCS12");
        empty.load(null, null);
        request(ClientBuilder.newBuilder().keyStore(keys, "unjw-fixture").trustStore(empty), args[0], false);
        request(ClientBuilder.newBuilder().sslContext(SSLContext.getInstance("TLS")), args[0], false);
        builder = ClientBuilder.newBuilder().keyStore(keys, "unjw-fixture").trustStore(peers);
        request(builder, args[0], true);
        if (SSLContext.getDefault() != defaults) throw new AssertionError("changed global context");
        System.out.println("ok");
    }
}
