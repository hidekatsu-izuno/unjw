import jakarta.ws.rs.core.EntityPart;
import jakarta.ws.rs.core.GenericType;
import jakarta.ws.rs.core.MultivaluedHashMap;
import java.io.ByteArrayInputStream;
import java.io.IOException;

public class RestPartProbe {
    static class Tracking extends ByteArrayInputStream {
        boolean closed;
        Tracking() { super(new byte[]{65, 66}); }
        public void close() throws IOException { closed = true; super.close(); }
    }
    static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }
    static void text() throws Exception {
        var headers = new MultivaluedHashMap<String,String>();
        headers.add("X-Tag", "initial");
        var builder = EntityPart.withName("field").content("café").headers(headers)
            .mediaType("text/plain;charset=ISO-8859-1");
        headers.add("X-Tag", "later");
        var part = builder.build();
        builder.header("x-tag", "new", "value");
        check(part.getHeaders().get("x-tag").size() == 1, "snapshot");
        check("initial".equals(part.getHeaders().getFirst("X-Tag")), "header");
        check("form-data; name=\"field\"".equals(part.getHeaders().getFirst("Content-Disposition")), "disposition");
        try { part.getHeaders().get("X-Tag").add("bad"); throw new AssertionError(); }
        catch (UnsupportedOperationException expected) {}
        try { part.getHeaders().clear(); throw new AssertionError(); }
        catch (UnsupportedOperationException expected) {}
        check(part.getFileName().isEmpty(), "no filename");
        check("café".equals(part.getContent(String.class)), "charset");
        try { part.getContent(String.class); throw new AssertionError(); }
        catch (IllegalStateException expected) {}
        byte[] data = builder.build().getContent(new GenericType<byte[]>(byte[].class));
        check(data.length == 4 && data[3] == -23, "encoded");
    }
    static void streams() throws Exception {
        Tracking input = new Tracking();
        var part = EntityPart.withName("file").content("a.bin", input).build();
        check(input.available() == 2 && !input.closed, "lazy");
        check("a.bin".equals(part.getFileName().get()), "filename");
        check("application/octet-stream".equals(part.getMediaType().toString()), "binary");
        check(part.getContent() == input && !input.closed, "stream");
        try { part.getContent(byte[].class); throw new AssertionError(); }
        catch (IllegalStateException expected) {}
        input.close();
        input = new Tracking();
        part = EntityPart.withName("name").content(input).build();
        check("text/plain".equals(part.getMediaType().toString()), "plain");
        check("AB".equals(part.getContent(String.class)) && input.closed, "close");
        input = new Tracking();
        part = EntityPart.withName("name").content(input).build();
        try { part.getContent(Object.class); throw new AssertionError(); }
        catch (IllegalArgumentException expected) {}
        check(input.closed, "error close");
    }
    public static void main(String[] args) throws Exception {
        text();
        streams();
        var part = EntityPart.withFileName("n").content(new byte[]{42}).build();
        check(part.getContent(byte[].class)[0] == 42, "bytes");
        try { EntityPart.withName("n").build(); throw new AssertionError(); }
        catch (IllegalStateException expected) {}
        try { EntityPart.withName("n").content(new Object()).build(); throw new AssertionError(); }
        catch (IllegalStateException expected) {}
        try { EntityPart.withName("n").content((Object)null); throw new AssertionError(); }
        catch (IllegalArgumentException expected) {}
        try { EntityPart.withName(null); throw new AssertionError(); }
        catch (IllegalArgumentException expected) {}
        System.out.println("PASS EntityPart");
    }
}
