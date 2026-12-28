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
            output.write(message.value().getBytes("UTF-8"));
        }
    }
    @POST
    @Produces(MediaType.MULTIPART_FORM_DATA)
    public List<EntityPart> writer() throws Exception {
        return List.of(EntityPart.withName("msg").content(new Message("custom"))
            .mediaType("application/probe").build());
    }
}
