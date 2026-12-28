import jakarta.ws.rs.ProcessingException;
import jakarta.ws.rs.core.GenericType;
import jakarta.ws.rs.core.Response;
import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.lang.annotation.Annotation;

public class RestBodyProbe {
    static class Source extends ByteArrayInputStream {
        int closes;
        Source() { super(new byte[]{65, (byte)233}); }
        public void close() throws IOException { closes++; super.close(); }
    }
    static class Broken extends InputStream {
        public int read() throws IOException { throw new IOException("read"); }
        public void close() throws IOException { throw new IOException("close"); }
    }
    static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }
    static void buffered() throws Exception {
        Source input = new Source();
        Response r = Response.ok(input).header("content-type", "text/plain;charset=ISO-8859-1").build();
        check(r.bufferEntity() && r.bufferEntity() && input.closes == 1, "buffer");
        byte[] raw = r.readEntity(byte[].class, new Annotation[0]);
        check(raw[0] == 65 && r.getEntity() == raw, "cache");
        raw[0] = 12;
        check("Aé".equals(r.readEntity(new GenericType<String>(String.class))), "charset");
        check(r.readEntity(InputStream.class).read() == 65, "cursor");
        check(r.readEntity(InputStream.class).read() == 65, "reset");
        r.close();
        r.close();
        check(r.isClosed() && input.closes == 1, "close");
        try { r.bufferEntity(); throw new AssertionError(); }
        catch (IllegalStateException expected) {}
    }
    static void ordinary() {
        Source input = new Source();
        Response r = Response.ok(input).build();
        check(r.readEntity(InputStream.class) == input && input.closes == 0, "raw");
        r.close();
        r.close();
        check(input.closes == 1, "raw close");
        input = new Source();
        r = Response.ok(input).build();
        check(r.readEntity(byte[].class)[0] == 65 && input.closes == 1, "consume");
        check(!r.bufferEntity(), "late buffer");
        try { r.readEntity(byte[].class); throw new AssertionError(); }
        catch (IllegalStateException expected) {}
        Response text = Response.ok("inline").build();
        check(!text.bufferEntity() && "inline".equals(text.readEntity(new GenericType<String>(String.class),
                new Annotation[0])), "inline");
        try { text.readEntity(byte[].class); throw new AssertionError(); }
        catch (IllegalStateException expected) {}
    }
    static void errors() {
        Response r = Response.ok(new Broken()).build();
        try { r.bufferEntity(); throw new AssertionError(); }
        catch (ProcessingException failure) {
            check("read".equals(failure.getCause().getMessage()), "read failure");
            check("close".equals(failure.getCause().getSuppressed()[0].getMessage()), "suppressed failure");
        }
        r = Response.ok(new Broken()).build();
        try { r.close(); throw new AssertionError(); }
        catch (ProcessingException failure) {
            check(r.isClosed() && "close".equals(failure.getCause().getMessage()), "close failure");
        }
        r.close();
    }
    public static void main(String[] args) throws Exception {
        buffered();
        ordinary();
        errors();
        System.out.println("PASS response bodies");
    }
}
