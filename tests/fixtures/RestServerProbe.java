import jakarta.annotation.Priority;
import jakarta.ws.rs.ext.ExceptionMapper;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.BeanParam;
import jakarta.ws.rs.POST;
import jakarta.ws.rs.PathParam;
import jakarta.ws.rs.QueryParam;
import jakarta.ws.rs.HeaderParam;
import jakarta.ws.rs.DefaultValue;
import jakarta.ws.rs.core.Response;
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
        public static class Input {
            @QueryParam("value") @DefaultValue("4") public int value;
        }
        @GET @Path("argument")
        public String argument(@BeanParam Input input) {
            return n + ":" + (++input.value);
        }
        @GET public String next() { return "counter-" + (++n); }
    }
    public static class Parent {
        @GET @Path("inherited") public String inherited() { return "parent"; }
        @GET @Path("shadowed") public String shadowed() { return "parent"; }
    }
    public static class Problem extends RuntimeException {}
    public static class Specific extends Problem {}
    public static class Child extends Specific {}
    public static abstract class Base<T extends Problem> implements ExceptionMapper<T> {}
    public static class GeneralMapper extends Base<Problem> {
        public Response toResponse(Problem e) { return Response.status(410).build(); }
    }
    @Priority(100)
    public static class SpecificMapper extends Base<Specific> {
        private int calls;
        public SpecificMapper(int n) { calls = n; }
        public Response toResponse(Specific e) {
            switch (++calls) {
                case 1: return Response.status(422).entity("specific").build();
                case 2: return null;
                default: throw new Problem();
            }
        }
    }
    public static class LowerPriority extends Base<Specific> {
        public Response toResponse(Specific e) { return Response.status(403).build(); }
    }
    @Priority(1)
    public static class NotRegistered extends Base<Child> {
        public Response toResponse(Child e) { return Response.status(403).build(); }
    }
    @Path("class")
    public static class Resource extends Parent {
        @Override public String shadowed() { return "hidden"; }
        public String ping(String other) { return "overload"; }
        @GET @Path("ping") public String ping() { return "pong"; }
        @GET @Path("item/{id}") public String item(@PathParam("id") String id) {
            return "item:" + id;
        }
        @GET @Path("item/special") public String special() { return "exact"; }
        @GET @Path("item/{id:([0-9]){1,4}}") public String number(
                @PathParam("id") int id, @QueryParam("q") @DefaultValue("default") String q,
                @HeaderParam("X-Tag") String tag) {
            return (id + 1) + "/" + q + "/" + tag;
        }
        @GET @Path("many")
        public String many(@QueryParam("q") java.util.List<String> values,
                @QueryParam("n") Set<Integer> distinct,
                @QueryParam("n") java.util.SortedSet<Integer> ordered,
                @QueryParam("default") @DefaultValue("fallback") java.util.List<String> defaults) {
            try {
                values.add("bad");
                throw new AssertionError("mutable query list");
            } catch (UnsupportedOperationException expected) {}
            return values + "/" + distinct.size() + "/" + ordered + "/" + defaults;
        }
        @GET @Path("explicit") public String ordinary() { return "ignored"; }
        @jakarta.ws.rs.HEAD @Path("explicit") public Response head() {
            return Response.status(202).header("X-Tag", "explicit").build();
        }
        @jakarta.ws.rs.OPTIONS @Path("explicit") public Response options() {
            return Response.ok("options").build();
        }
        @GET @Path("general") public String general() { throw new Problem(); }
        @GET @Path("specific") public String specific() { throw new Child(); }
        @GET @Path("problem") public String problem() {
            throw new jakarta.ws.rs.WebApplicationException(Response.status(409)
                .header("X-Problem", "conflict").entity("retry").build());
        }
        @GET @Path("broken") public String broken() {
            throw new NumberFormatException("resource failure");
        }
        @GET @Path("header") public String header(@HeaderParam("X-Tag") int tag) {
            return Integer.toString(tag);
        }
        @GET @Path("numeric/{n}") public String numeric(@PathParam("n") int n) {
            return Integer.toString(n);
        }
        @GET @Path("generic") public Response generic() {
            var data = new jakarta.ws.rs.core.GenericEntity<byte[]>(new byte[]{0,-1,42}, byte[].class);
            return Response.ok(data).build();
        }
        @GET @Path("empty") public Response empty() {
            return Response.status(202).header("X-Tag","empty").build();
        }
        @POST @Path("message") public Response message(String text) {
            return Response.status(201).header("X-Tag","one").header("X-Tag","two")
                .entity(text).type("text/plain;charset=UTF-8").build();
        }
        static int received;
        @POST @Path("raw") public byte[] raw(byte[] data) {
            received++;
            return data;
        }
        @GET @Path("received") public String received() { return Integer.toString(received); }
        @GET @Path("stop") public String stop() {
            live.stop().toCompletableFuture().join();
            return "stopped";
        }
    }
    @Path("hidden")
    public static class Hidden {
        @GET public String hidden() { return "unexpected"; }
    }
    public Set<Class<?>> getClasses() { return Set.of(Resource.class, GeneralMapper.class, LowerPriority.class); }
    public Set<Object> getSingletons() { return Set.of(new Counter(), new SpecificMapper(0)); }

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
            builder.protocol("HTTPS").sslContext(context).property("unjw.rest.maxRequestBytes", 8);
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
