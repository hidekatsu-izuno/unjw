import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.SeBootstrap;
import jakarta.ws.rs.core.Application;
import java.security.KeyStore;
import java.util.Set;
import java.util.concurrent.CompletionException;
import javax.net.ssl.KeyManagerFactory;
import javax.net.ssl.SSLContext;

public class RestServerProbe extends Application {
    static SeBootstrap.Instance live;
    @Path("count")
    public static class Counter {
        int n;
        @GET public String next() { return "counter-" + (++n); }
    }
    @Path("class")
    public static class Resource {
        @GET @Path("ping") public String ping() { return "pong"; }
        @GET @Path("stop") public String stop() {
            live.stop().toCompletableFuture().join();
            return "stopped";
        }
    }
    @Path("hidden")
    public static class Hidden {
        @GET public String hidden() { return "unexpected"; }
    }
    public Set<Class<?>> getClasses() { return Set.of(Resource.class); }
    public Set<Object> getSingletons() { return Set.of(new Counter()); }

    public static void main(String[] args) throws Exception {
        if (new Hidden().hidden().isEmpty()) throw new AssertionError();
        var builder = SeBootstrap.Configuration.builder().host("127.0.0.1").rootPath("/api").port(0);
        if ("tls".equals(args[0])) {
            var store = KeyStore.getInstance("PKCS12");
            var password = "unjw-fixture".toCharArray();
            try (var in = RestServerProbe.class.getResourceAsStream("/server.p12")) {
                store.load(in, password);
            }
            var keys = KeyManagerFactory.getInstance(KeyManagerFactory.getDefaultAlgorithm());
            keys.init(store, password);
            var context = SSLContext.getInstance("TLS");
            context.init(keys.getKeyManagers(), null, null);
            builder.protocol("HTTPS").sslContext(context);
        }
        var config = builder.build();
        if ("deny".equals(args[0])) {
            try {
                SeBootstrap.start(new Application(), config).toCompletableFuture().join();
                throw new AssertionError("unexpected bind");
            } catch (CompletionException expected) { System.out.println("denied"); }
            return;
        }
        live = ("tls".equals(args[0]) ? SeBootstrap.start(RestServerProbe.class, config)
            : SeBootstrap.start(new RestServerProbe(), config)).toCompletableFuture().join();
        int port = live.configuration().port();
        if (port <= 0 || config.port() != 0 || live.configuration().baseUri().getPort() != port)
            throw new AssertionError("invalid port");
        try {
            SeBootstrap.start(new Application(), builder.port(port).build()).toCompletableFuture().join();
            throw new AssertionError("port already in use");
        } catch (CompletionException expected) {}
        System.out.println("ready " + port);
        System.out.flush();
    }
}
