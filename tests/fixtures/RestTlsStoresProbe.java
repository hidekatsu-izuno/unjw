import jakarta.ws.rs.ProcessingException;
import jakarta.ws.rs.client.ClientBuilder;
import java.security.KeyStore;
import java.util.Arrays;
import javax.net.ssl.SSLContext;

public class RestTlsStoresProbe {
    static KeyStore store(String name) throws Exception {
        KeyStore store = KeyStore.getInstance("PKCS12");
        try (var data = RestTlsStoresProbe.class.getResourceAsStream("/" + name + ".p12")) {
            store.load(data, "unjw-fixture".toCharArray());
        }
        return store;
    }

    static void request(ClientBuilder builder, String uri, boolean allowed) {
        try (var client = builder.build()) {
            String result = client.target(uri).request().get(String.class);
            if (!allowed || !"verified".equals(result)) throw new AssertionError(result);
        } catch (ProcessingException error) {
            if (allowed) throw error;
        }
    }

    public static void main(String[] args) throws Exception {
        var keys = store("client");
        var peers = store("trust");
        var builder = ClientBuilder.newBuilder().trustStore(peers);
        request(builder, args[0], false);
        char[] password = "unjw-fixture".toCharArray();
        builder.keyStore(keys, password);
        Arrays.fill(password, (char) 0);
        request(builder, args[0], true);
        var defaults = SSLContext.getDefault();
        builder.sslContext(defaults);
        try (var client = builder.build()) {
            if (client.getSslContext() != defaults) throw new AssertionError("context");
        }
        builder.trustStore(peers);
        request(builder, args[0], false);
        builder = ClientBuilder.newBuilder().keyStore(keys, "unjw-fixture").trustStore(peers);
        request(builder, args[0], true);
        System.out.println("ok");
    }
}
