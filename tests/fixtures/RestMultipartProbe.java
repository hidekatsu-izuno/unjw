import jakarta.ws.rs.*;
import jakarta.ws.rs.ext.*;
import java.lang.annotation.Annotation;
import java.lang.reflect.Type;
import jakarta.ws.rs.client.*;
import jakarta.ws.rs.core.*;
import java.io.*;
import java.util.*;

public class RestMultipartProbe {
    static final GenericType<List<EntityPart>> TYPE = new GenericType<List<EntityPart>>() {};
    static int constructed;
    static class Token {
        final String text;
        Token(String text) { this.text = text; }
    }
    @Provider @Produces("application/probe") @Consumes("application/probe")
    public static class Codec implements MessageBodyReader<Token>, MessageBodyWriter<Token> {
        public Codec() { constructed++; }
        public boolean isWriteable(Class<?> raw, Type type, Annotation[] annotations, MediaType media) {
            return raw == Token.class && type == raw;
        }
        public boolean isReadable(Class<?> raw, Type type, Annotation[] annotations, MediaType media) {
            return raw == Token.class && type == raw;
        }
        public void writeTo(Token value, Class<?> raw, Type type, Annotation[] a, MediaType media,
                            MultivaluedMap<String,Object> headers, OutputStream out) throws IOException {
            headers.putSingle("X-Codec","token");
            if (value.text.isEmpty()) throw new IOException("no data");
            out.write(value.text.getBytes("UTF-8"));
        }
        public Token readFrom(Class<Token> raw, Type type, Annotation[] a, MediaType media,
                              MultivaluedMap<String,String> headers, InputStream in) throws IOException {
            check("token".equals(headers.getFirst("x-codec")), "reader headers");
            return new Token(new String(in.readAllBytes(),"UTF-8"));
        }
    }
    public static class ClientOnly implements MessageBodyWriter<Object> {
        public boolean isWriteable(Class<?> raw, Type type, Annotation[] a, MediaType media) {
            throw new AssertionError("client registration leaked");
        }
        public void writeTo(Object o, Class<?> raw, Type type, Annotation[] a, MediaType media,
                            MultivaluedMap<String,Object> headers, OutputStream out) {}
    }
    static final byte[] BINARY = new byte[] {0, -1, 13, 10, 45, 45, 88, 89, 90, 0};
    static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
    static List<EntityPart> parts() throws Exception {
        return List.of(
            EntityPart.withName("tag").content("café").mediaType("text/plain;charset=UTF-8")
                .header("X-Tag", "one", "two").build(),
            EntityPart.withName("tag").content("second").build(),
            EntityPart.withName("upload").content("a;b.bin",new ByteArrayInputStream(BINARY)).build(),
            EntityPart.withName("token").content(new Token("payload"),new GenericType<Token>(Token.class))
                .mediaType("application/probe").build());
    }
    static void verify(List<EntityPart> data) throws Exception {
        check(data.size() == 4, "size");
        check(data.get(0).getName().equals("tag"), "name");
        check(data.get(0).getHeaders().get("x-tag").equals(List.of("one","two")), "headers");
        check(data.get(0).getContent(String.class).equals("café"), "charset");
        check(data.get(1).getName().equals("tag"), "duplicate");
        check(data.get(1).getContent(String.class).equals("second"), "second");
        check(data.get(2).getFileName().get().equals("a;b.bin"), "filename");
        check("payload".equals(data.get(3).getContent(Token.class).text),"provider");
        check(constructed==1,"shared provider");
        check(Arrays.equals(data.get(2).getContent(byte[].class),BINARY), "binary");
    }
    public static void main(String[] args) throws Exception {
        try (Client client = ClientBuilder.newClient()) {
            WebTarget target=client.target(args[0]);
            client.register(new ClientOnly());
            try {
                EntityPart.withName("no").content(new Object()).build();
                throw new AssertionError("unsupported part");
            } catch (IllegalStateException expected) {}
            try {
                EntityPart.withName("bad").content(new Token("")).mediaType("application/probe").build();
                throw new AssertionError("writer failed");
            } catch (IOException expected) {}
            try (Response response=target.request().post(Entity.entity(parts(),"multipart/form-data;boundary=X"))) {
                check(response.getStatus()==200, "status");
                check(response.bufferEntity(), "buffer");
                try {
                    response.readEntity(new GenericType<List<String>>() {});
                    throw new AssertionError("unrelated list type");
                } catch (ProcessingException expected) {}
                verify(response.readEntity(TYPE));
                verify(response.readEntity(TYPE));
            }
            GenericEntity<List<EntityPart>> wrapped=new GenericEntity<List<EntityPart>>(parts()) {};
            verify(target.request().post(Entity.entity(wrapped,MediaType.MULTIPART_FORM_DATA_TYPE),TYPE));
            for (String path : List.of("truncated","missing","wrong")) {
                try {
                    target.path(path).request().get(TYPE);
                    throw new AssertionError(path);
                } catch (ProcessingException expected) {}
            }
            for (String body : List.of("body\r\n--X\r\nother","--X--")) {
                try {
                    var bad = EntityPart.withName("x").content(body).build();
                    target.request().post(Entity.entity(List.of(bad),"multipart/form-data;boundary=X"));
                    throw new AssertionError("boundary collision");
                } catch (ProcessingException expected) {}
            }
            try {
                var bad = EntityPart.withName("x").content("body").header("X-Test","v\r\nInjected: yes").build();
                target.request().post(Entity.entity(List.of(bad),"multipart/form-data"));
                throw new AssertionError("header injection");
            } catch (ProcessingException | IllegalArgumentException expected) {}
        }
        System.out.println("ok");
    }
}
