import java.io.*;
import java.nio.ByteBuffer;
import java.nio.channels.*;
import java.nio.file.*;
import java.util.logging.*;

public class CoreLibraryIoProbe extends ClassLoader {
    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static void buffers() throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        try (InputStream in = CoreLibraryIoProbe.class.getResourceAsStream("BufferPayload.class")) {
            byte[] block = new byte[4096];
            int size;
            while ((size = in.read(block)) >= 0) out.write(block, 0, size);
        }
        byte[] data = out.toByteArray();
        for (int i = 0; i < 3; i++) {
            ByteBuffer b = i == 0 ? ByteBuffer.allocateDirect(data.length + 4)
                                  : ByteBuffer.allocate(data.length + 4);
            b.position(2);
            b.put(data);
            b.flip();
            b.position(2);
            if (i == 2) b = b.asReadOnlyBuffer();
            new CoreLibraryIoProbe().defineClass("BufferPayload", b, null);
            check(b.remaining() == 0, "buffer " + i);
        }
    }

    private static class Source implements ReadableByteChannel {
        boolean open = true;
        boolean first = true;
        IOException failure;
        Source(IOException failure) { this.failure = failure; }
        public boolean isOpen() { return open; }
        public void close() { open = false; }
        public int read(ByteBuffer b) throws IOException {
            if (!first) throw failure;
            first = false;
            b.put((byte) 42);
            return 1;
        }
    }

    private static void transfer() throws IOException {
        try (FileChannel dest = FileChannel.open(Paths.get("transfer"),
                StandardOpenOption.CREATE, StandardOpenOption.WRITE)) {
            check(dest.transferFrom(new Source(new IOException()), 0, 2) == 1, "partial");
            try {
                dest.transferFrom(new Source(new ClosedByInterruptException()), 0, 2);
                throw new AssertionError("lost interrupt");
            } catch (ClosedByInterruptException expected) {
                // The second read interrupted a partial transfer.
            }
        }
    }

    private static class InterruptedOutput extends OutputStream {
        boolean timeout;
        public void write(int b) throws IOException {
            if (timeout) throw new java.net.SocketTimeoutException();
            Thread.interrupted();
            throw new InterruptedIOException();
        }
    }

    private static class Errors extends ErrorManager {
        Exception last;
        public void error(String msg, Exception x, int code) { last = x; }
    }

    private static void logging() {
        InterruptedOutput output = new InterruptedOutput();
        StreamHandler h = new StreamHandler(output, new SimpleFormatter());
        Errors errors = new Errors();
        h.setErrorManager(errors);
        h.publish(new LogRecord(Level.INFO, "test"));
        Thread.currentThread().interrupt();
        h.flush();
        check(Thread.interrupted(), "log interrupt");
        check(errors.last instanceof InterruptedIOException, "log error");
        output.timeout = true;
        h.publish(new LogRecord(Level.INFO, "timeout"));
        h.flush();
        check(!Thread.interrupted() && errors.last instanceof java.net.SocketTimeoutException, "timeout");
    }

    public static void main(String[] args) throws Exception {
        buffers();
        transfer();
        logging();
    }
}

class BufferPayload {}
