import jakarta.ws.rs.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.ext.*;
import java.io.*;
import java.lang.annotation.Annotation;
import java.lang.reflect.Type;
import java.nio.charset.StandardCharsets;
import java.util.Set;

public class RestServerProvidersProbe extends Application {
    static SeBootstrap.Instance live;
    public record Message(String value) {}

    @Produces("application/example") @Consumes("application/example")
    public static class Writer implements MessageBodyWriter<Message>, MessageBodyReader<Message> {
        final String prefix;
        int calls;
        public Writer(String prefix) { this.prefix=prefix; }
        public boolean isReadable(Class<?> raw, Type type, Annotation[] annotations, MediaType media) {
            return raw==Message.class && type==raw && media.getSubtype().equals("example");
        }
        public Message readFrom(Class<Message> raw, Type type, Annotation[] annotations, MediaType media,
                                MultivaluedMap<String,String> headers, InputStream stream) throws IOException {
            return new Message(headers.getFirst("X-INPUT")+":"+calls+":"+new String(stream.readAllBytes(),StandardCharsets.UTF_8));
        }
        public boolean isWriteable(Class<?> raw, Type type, Annotation[] annotations, MediaType media) {
            return raw==Message.class && type==raw && annotations.length>0;
        }
        public void writeTo(Message value, Class<?> raw, Type type, Annotation[] annotations,
                            MediaType media, MultivaluedMap<String,Object> headers,
                            OutputStream output) throws IOException {
            if (value.value()==null) throw new IOException("writer failed");
            headers.putSingle("X-Writer",prefix+ ++calls);
            output.write((prefix+value.value()).getBytes(StandardCharsets.UTF_8));
        }
    }
    @Provider @Produces("application/example")
    public static class Hidden extends Writer {
        public Hidden() { super("hidden"); throw new AssertionError("unregistered"); }
    }
    @Produces("text/plain") @Consumes("text/plain")
    public static class Other extends Writer {
        public Other() { super("other"); }
    }
    public Set<Class<?>> getClasses() { return Set.of(Resource.class,Other.class,RestParameterResource.class,RestInjectionResource.class); }
    public Set<Object> getSingletons() { return Set.of(new Writer("single"), new RestParameterResource.Converters()); }

    @Path("messages")
    public static class Resource {
        @GET @Produces("application/example")
        public Message direct() { return new Message("direct"); }

        @GET @Path("response")
        public Response response() {
            return Response.status(201).header("X-Original","intact")
                .type("application/example").entity(new Message("response")).build();
        }
        @GET @Path("other") @Produces("text/plain")
        public Message other() { return new Message("other"); }
        @POST @Produces("application/example")
        public Message echo(Message value) { return value; }
        @POST @Path("text")
        public String text(String value) { return value; }
        @POST @Path("bytes")
        public byte[] bytes(byte[] value) { return value; }
        @GET @Path("negotiated") @Produces({"application/example","text/plain"})
        public Message negotiated() { return new Message("selected"); }
        @POST @Path("limited") @Consumes("text/plain")
        public String limited(String text) { return text; }
        @GET @Path("variant") @Produces("text/plain")
        public String plain() { return "plain"; }
        @GET @Path("variant") @Produces("application/json")
        public String json() { return "42"; }
        @POST @Path("variant/{key}") @Consumes("text/plain") @Produces("text/plain")
        public String textVariant(@PathParam("key") String key, String text) {
            return key + ":" + text;
        }
        @POST @Path("variant/{id}") @Consumes("application/octet-stream") @Produces("application/octet-stream")
        public byte[] binaryVariant(byte[] bytes) { return bytes; }
        @GET @Path("latin") @Produces("text/plain;charset=ISO-8859-1")
        public String latin() { return "café"; }
        @GET @Path("error") @Produces("application/example")
        public Message error() { return new Message(null); }
        @GET @Path("stop")
        public String stop() { live.stop().toCompletableFuture().join(); return "stopped"; }
    }
    public static void main(String[] args) {
        var config=SeBootstrap.Configuration.builder().host("127.0.0.1").port(0).rootPath("/api").build();
        live=SeBootstrap.start(new RestServerProvidersProbe(),config).toCompletableFuture().join();
        System.out.println(live.configuration().port());
        System.out.flush();
    }
}
