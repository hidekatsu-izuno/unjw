import jakarta.ws.rs.SeBootstrap.Configuration;
import java.util.Optional;

public class RestConfigurationProbe {
    private static void show(Configuration config) {
        System.out.println(config.baseUri());
        System.out.println(config.property("custom"));
        System.out.println(config.hasProperty("missing"));
    }

    public static void main(String[] args) throws Exception {
        var builder = Configuration.builder();
        var a = builder.protocol("HTTPS").host("example.test").port(8443)
                .rootPath("/items").property("custom", "before").build();
        show(a);
        var b = builder.from((name, type) -> Configuration.PORT.equals(name)
                ? Optional.of(8081) : Optional.empty())
                .host("other.test").property("custom", "after").build();
        show(b);
        // Jersey shares the builder map. unjw snapshots properties at build().
        if (args.length != 0 && (!"before".equals(a.property("custom")) || a.port() != 8443))
            throw new AssertionError("configuration changed after build");
        var defaults = Configuration.builder().build();
        System.out.println(defaults.protocol() + "/" + defaults.host() + defaults.rootPath());
        System.out.println(defaults.sslClientAuthentication());
        // The spec requires the default SSLContext. Jersey returns null here.
        if (args.length != 0 && defaults.sslContext() != javax.net.ssl.SSLContext.getDefault())
            throw new AssertionError("wrong default TLS context");
    }
}
