import jakarta.annotation.Priority;
import jakarta.ws.rs.RuntimeType;
import jakarta.ws.rs.client.*;
import jakarta.ws.rs.core.*;
import java.net.URI;
import java.util.Map;

public class RestFilterProbe {
    @jakarta.ws.rs.ConstrainedTo(RuntimeType.SERVER)
    public static class ServerOnly implements jakarta.ws.rs.ext.WriterInterceptor {
        public ServerOnly() { throw new AssertionError("server provider constructed by client"); }
        public void aroundWriteTo(jakarta.ws.rs.ext.WriterInterceptorContext c) { throw new AssertionError(); }
    }
    static String calls = "";
    static void check(boolean value, String label) {
        if (!value) throw new AssertionError(label + " / " + calls);
    }

    @Priority(80)
    public static class First implements ClientRequestFilter, ClientResponseFilter {
        public void filter(ClientRequestContext req) {
            calls += "a";
            check("start".equals(req.getProperty("token")), "property");
            check(req.getHeaders().getFirst("X-Order") == null, "request reused");
            req.getHeaders().putSingle("Accept", "text/plain;q=0.2,application/json");
            req.getHeaders().putSingle("Accept-Language", "en-US;q=0.2, ja-JP");
            req.getHeaders().putSingle("Cookie", "first=one; second=\"two\"");
            check(req.getAcceptableMediaTypes().get(0).getSubtype().equals("json"),"media order");
            check(req.getAcceptableLanguages().get(0).getLanguage().equals("ja"),"languages");
            check("two".equals(req.getCookies().get("second").getValue()),"cookie");
            req.getHeaders().putSingle("Cookie","first=changed");
            check(req.getCookies().size()==1 && "changed".equals(req.getCookies().get("first").getValue()),"updated cookie");
            req.getHeaders().remove("Cookie");
            req.getHeaders().remove("Accept-Language");
            req.getHeaders().remove("Accept");
            check(req.getCookies().isEmpty(),"removed cookie");
            req.setProperty("token", "changed");
            req.getHeaders().add("X-Order", "a");
            check("GET".equals(req.getMethod()), "method");
            check(req.getClient() != null && req.getConfiguration().isRegistered(First.class), "client");
            if (req.getUri().getPath().equals("/abort")) {
                req.abortWith(Response.status(409).entity("local").build());
            } else {
                req.setUri(req.getUri().resolve("/filtered"));
            }
        }
        public void filter(ClientRequestContext req, ClientResponseContext res) {
            calls += "A";
            check("changed".equals(req.getProperty("token")), "response property");
            check("yes".equals(res.getHeaderString("X-Response")), "response header");
            res.setStatus(202);
        }
    }
    public static class Second implements ClientRequestFilter, ClientResponseFilter {
        public void filter(ClientRequestContext req) {
            calls += "b";
            check("a".equals(req.getHeaderString("x-order")), "header change");
            req.getHeaders().putSingle("X-Order", "ab");
        }
        public void filter(ClientRequestContext req, ClientResponseContext res) {
            calls += "B";
            check(res.getStatus() == 409 || res.getStatus() == 200, "original status");
            res.getHeaders().putSingle("X-Response", "yes");
        }
    }
    public static class Late implements ClientRequestFilter {
        public void filter(ClientRequestContext req) { throw new AssertionError("late filter"); }
    }
    public static class Nested implements Feature {
        public boolean configure(FeatureContext context) {
            check(context.getConfiguration().isEnabled(Parent.class), "nested order");
            context.register(First.class);
            return true;
        }
    }
    public static class Parent implements Feature {
        int count;
        public boolean configure(FeatureContext context) {
            count++;
            context.property("configured", "yes").register(Nested.class).register(Parent.class);
            return true;
        }
    }
    public static class Off implements Feature {
        public boolean configure(FeatureContext context) { return false; }
    }
    public static class Broken implements Feature {
        public boolean configure(FeatureContext context) {
            context.property("partial", "no");
            throw new IllegalStateException("failed");
        }
    }
    static void features(String address) throws Exception {
        var parent = new Parent();
        var builder = ClientBuilder.newBuilder().register(parent).register(Off.class);
        check(!builder.getConfiguration().isEnabled(Parent.class), "builder registration");
        try (Client client = builder.build()) {
            var config = client.getConfiguration();
            check(config.isEnabled(parent) && config.isEnabled(Parent.class), "feature");
            check(config.isEnabled(Nested.class) && config.isRegistered(First.class), "nested");
            check(config.isRegistered(Off.class) && !config.isEnabled(Off.class), "disabled");
            check("yes".equals(config.getProperty("configured")), "feature property");
            check(builder.getConfiguration().getProperty("configured") == null, "builder isolation");
            var target = client.target(address).path("abort");
            check(target.getConfiguration().isEnabled(parent), "inheritance");
            target.request();
            check(parent.count == 1, "reconfiguration");
            target.register(Broken.class);
            try { target.request(); throw new AssertionError("broken feature"); }
            catch (IllegalStateException expected) {}
            check(!target.getConfiguration().hasProperty("partial"), "partial publication");
            check(!config.isRegistered(Broken.class), "target isolation");
        }
    }

    static final class External implements Configuration {
        final Configuration source;
        External(Configuration source) { this.source = source; }
        public jakarta.ws.rs.RuntimeType getRuntimeType() { return source.getRuntimeType(); }
        public Map<String,Object> getProperties() { return source.getProperties(); }
        public Object getProperty(String name) { return source.getProperty(name); }
        public java.util.Collection<String> getPropertyNames() { return source.getPropertyNames(); }
        public boolean isEnabled(Feature feature) { return false; }
        public boolean isEnabled(Class<? extends Feature> feature) { return false; }
        public boolean isRegistered(Object object) { return source.isRegistered(object); }
        public boolean isRegistered(Class<?> type) { return source.isRegistered(type); }
        public java.util.Set<Class<?>> getClasses() { return source.getClasses(); }
        public java.util.Set<Object> getInstances() { return source.getInstances(); }
        public Map<Class<?>,Integer> getContracts(Class<?> cl) { return source.getContracts(cl); }
    }
    public static void main(String[] args) throws Exception {
        features(args[0]);
        var second = new Second();
        var builder = ClientBuilder.newBuilder().register(second, Map.of(
            ClientRequestFilter.class, 100, ClientResponseFilter.class, 200));
        builder.register(ServerOnly.class);
        builder.register(First.class);
        builder.register(new Second(), 1);
        var config = builder.getConfiguration();
        check(config.isRegistered(second) && config.isRegistered(Second.class), "registration");
        check(config.getClasses().contains(First.class) && config.getInstances().contains(second), "sets");
        check(config.getContracts(Second.class).get(ClientResponseFilter.class) == 200, "duplicate");
        check(config.getContracts(First.class).get(ClientRequestFilter.class) == 80, "annotation");
        try (Client copied = ClientBuilder.newClient(new External(config))) {
            check(copied.getConfiguration().isRegistered(second), "external instance");
            check(copied.getConfiguration().getClasses().contains(First.class), "external class");
            check(copied.getConfiguration().getContracts(Second.class).get(ClientResponseFilter.class) == 200,
                "external priority");
            try (var local = copied.target(args[0]).path("abort").request().property("token", "start").get()) {
                check("aBA".equals(calls) && local.getStatus() == 202, "external filters");
            }
        }
        try (Client client = ClientBuilder.newClient(config)) {
            var target = client.target(args[0]);
            client.register(new Late(), ClientRequestFilter.class);
            check(!target.getConfiguration().isRegistered(Late.class), "independence");
            var call = target.path("abort").request().property("token", "start").buildGet();
            for (int i = 0; i < 2; i++) {
                calls = "";
                try (var response = call.invoke()) {
                    check("aBA".equals(calls), "abort order");
                    check(response.getStatus() == 202 && "local".equals(response.getEntity()), "abort");
                }
            }
            calls = "";
            var http = target.path("original").request().buildGet().property("token", "start");
            try (var response = http.invoke()) {
                check("abBA".equals(calls), "order");
                check(response.getStatus() == 202 && "filtered".equals(response.readEntity(String.class)), "body");
            }
            calls = "";
            try (var response = http.submit().get()) {
                check("abBA".equals(calls), "async filter order");
                check(response.getStatus() == 202 && "filtered".equals(response.readEntity(String.class)), "async body");
            }
        }
        System.out.println("ok");
    }
}
