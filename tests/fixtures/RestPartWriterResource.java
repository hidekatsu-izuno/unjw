import jakarta.ws.rs.*;
import jakarta.ws.rs.core.*;
import java.util.List;

@Path("upload/writer")
public class RestPartWriterResource {
    public record Message(String value) {}
    @jakarta.ws.rs.ext.Provider
    @Produces("application/probe")
    public static class MessageWriter implements jakarta.ws.rs.ext.MessageBodyWriter<Message> {
        public boolean isWriteable(Class<?> raw, java.lang.reflect.Type type,
                                   java.lang.annotation.Annotation[] annotations, MediaType media) {
            return raw == Message.class;
        }
        public void writeTo(Message message, Class<?> raw, java.lang.reflect.Type type,
                            java.lang.annotation.Annotation[] annotations, MediaType media,
                            MultivaluedMap<String,Object> headers, java.io.OutputStream output)
                            throws java.io.IOException {
            headers.putSingle("X-Provider", annotations.length > 0 ? "written" : "part");
            output.write(message.value().getBytes("UTF-8"));
        }
    }
    @jakarta.ws.rs.ext.Provider
    @Consumes("application/probe")
    public static class MessageReader implements jakarta.ws.rs.ext.MessageBodyReader<Message> {
        public boolean isReadable(Class<?> raw, java.lang.reflect.Type type,
                                  java.lang.annotation.Annotation[] annotations, MediaType media) {
            return raw == Message.class && type == raw;
        }
        public Message readFrom(Class<Message> raw, java.lang.reflect.Type type,
                                java.lang.annotation.Annotation[] annotations, MediaType media,
                                MultivaluedMap<String,String> headers, java.io.InputStream input)
                                throws java.io.IOException {
            return new Message(headers.getFirst("X-INPUT")+":"+new String(input.readAllBytes(),"UTF-8"));
        }
    }
    @POST @Path("echo") @Produces("application/probe")
    public Message echo(Message message) { return message; }
    @POST @Path("fallback")
    public String fallback(String text) { return text; }
    @POST @Path("direct") @Produces("application/probe")
    public Message direct() { return new Message("direct"); }
    @POST @Path("response") @Produces("application/probe")
    public Response response() {
        return Response.status(201).entity(new GenericEntity<Message>(new Message("response")) {})
            .header("X-Original", "original").build();
    }
    @POST
    @Produces(MediaType.MULTIPART_FORM_DATA)
    public List<EntityPart> writer() throws Exception {
        return List.of(EntityPart.withName("msg").content(new Message("custom"))
            .mediaType("application/probe").build());
    }
}
