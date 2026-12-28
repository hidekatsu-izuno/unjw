import jakarta.ws.rs.ProcessingException;
import jakarta.ws.rs.RuntimeType;
import jakarta.ws.rs.WebApplicationException;
import jakarta.ws.rs.client.ClientBuilder;
import jakarta.ws.rs.client.Entity;
import jakarta.ws.rs.core.GenericType;
import jakarta.ws.rs.core.Response;
import java.util.concurrent.TimeUnit;

public class RestTransportProbe {
    static void check(boolean ok, String detail) {
        if (!ok) throw new AssertionError(detail);
    }

    public static void main(String[] args) throws Exception {
        var builder = ClientBuilder.newBuilder().connectTimeout(5, TimeUnit.SECONDS)
            .readTimeout(5, TimeUnit.SECONDS).property("test", "original");
        if (args[0].startsWith("https:")) builder.sslContext(javax.net.ssl.SSLContext.getDefault());
        var client = builder.build();
        builder.property("test", "changed");
        check(client.getConfiguration().getRuntimeType() == RuntimeType.CLIENT, "runtime");
        check("original".equals(client.getConfiguration().getProperty("test")), "snapshot");
        try (var copy = ClientBuilder.newClient(client.getConfiguration())) {
            check("original".equals(copy.getConfiguration().getProperty("test")), "configuration copy");
            copy.property("test", null);
            check(!copy.getConfiguration().hasProperty("test"), "remove");
            check("original".equals(client.getConfiguration().getProperty("test")), "independent copy");
        }
        var root = client.target(args[0]);
        var target = root.path("books/{id}").resolveTemplate("id", 5).queryParam("a", "b");
        check(target.getUri().toString().endsWith("/books/5?a=b"), "path");
        check(!root.getUri().toString().contains("books"), "mutated");
        var request = target.request("text/plain").header("X-Count", 3);
        var pending = request.buildGet();
        if (args.length > 1) {
            try { pending.invoke(); throw new AssertionError("network allowed"); }
            catch (ProcessingException expected) { System.out.println("denied"); }
            return;
        }
        try (Response reply = pending.invoke()) {
            check(reply.getStatus() == 200, "status");
            check("ok".equals(reply.getHeaderString("X-STATUS")), "headers");
            check("café".equals(reply.readEntity(String.class)), "decode");
        }
        check("café".equals(request.get(new GenericType<String>(String.class))), "typed");
        check("sent".equals(root.path("echo").request().post(Entity.text("café"), String.class)), "post");
        try { root.path("missing").request().get(String.class); throw new AssertionError("error status"); }
        catch (WebApplicationException expected) {
            try (Response response = expected.getResponse()) {
                check(response.getStatus() == 404, "missing");
                check("missing".equals(response.readEntity(String.class)), "error body");
            }
        }
        client.close();
        client.close();
        try { pending.invoke(); throw new AssertionError("closed invocation"); }
        catch (IllegalStateException expected) {}
        try { root.request(); throw new AssertionError("closed target"); }
        catch (IllegalStateException expected) {}
        System.out.println("ok");
    }
}
