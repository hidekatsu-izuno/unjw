import jakarta.ws.rs.SeBootstrap.Configuration;
import java.util.Optional;

public class RestConfigurationProbe {
    public static void main(String[] args) {
        var builder = Configuration.builder();
        var a = builder.protocol("HTTPS").host("example.test").port(8443)
                .rootPath("/items").property("custom", "before").build();
        var b = builder.from((name, type) -> Configuration.PORT.equals(name)
                ? Optional.of(8081) : Optional.empty())
                .host("other.test").property("custom", "after").build();
        for (var config : new Configuration[]{a, b}) {
            System.out.println(config.baseUri());
            System.out.println(config.property("custom"));
            System.out.println(config.hasProperty("missing"));
        }
        var defaults = Configuration.builder().build();
        System.out.println(defaults.protocol() + "/" + defaults.host() + defaults.rootPath());
        System.out.println(defaults.sslClientAuthentication());
        System.out.println(defaults.sslContext() != null);
    }
}
