// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.servlet.*;
import jakarta.servlet.http.*;
import java.io.*;
import java.lang.reflect.Proxy;
import java.util.*;
import org.junit.jupiter.api.Test;
import static java.nio.charset.StandardCharsets.UTF_8;
import static org.junit.jupiter.api.Assertions.*;

class ServletUpgradeTest {
    static class Input extends ServletInputStream {
        final ByteArrayInputStream data;
        ReadListener listener;
        Input(String text) { super(); data = new ByteArrayInputStream(text.getBytes(UTF_8)); }
        public int read() { return data.read(); }
        public boolean isReady() { return true; }
        public boolean isFinished() { return data.available() == 0; }
        public void setReadListener(ReadListener value) {
            if (listener != null) throw new IllegalStateException();
            listener = value;
        }
        void deliver() {
            try {
                if (!isFinished()) listener.onDataAvailable();
                if (isFinished()) listener.onAllDataRead();
            } catch (IOException e) {
                listener.onError(e);
            }
        }
    }

    static class Output extends ServletOutputStream {
        final ByteArrayOutputStream data = new ByteArrayOutputStream();
        WriteListener listener;
        boolean writable;
        public void write(int b) throws IOException {
            if (!isReady()) throw new IOException("not ready");
            data.write(b);
        }
        public boolean isReady() { return writable; }
        public void setWriteListener(WriteListener value) { listener = value; }
        void deliver() {
            try { listener.onWritePossible(); }
            catch (IOException e) { listener.onError(e); }
        }
    }

    static class Link implements WebConnection {
        final Input input;
        final Output output = new Output();
        boolean closed;
        Link(String text) { input = new Input(text); }
        public ServletInputStream getInputStream() { return input; }
        public ServletOutputStream getOutputStream() { return output; }
        public void close() { closed = true; }
    }

    static class Echo implements HttpUpgradeHandler {
        WebConnection link;
        String line;
        final List<String> events = new ArrayList<>();
        public void init(WebConnection connection) {
            link = connection;
            try {
                var input = connection.getInputStream();
                var output = connection.getOutputStream();
                input.setReadListener(new ReadListener() {
                    public void onDataAvailable() throws IOException {
                        byte[] bytes = new byte[32];
                        int count = input.readLine(bytes, 0, bytes.length);
                        if (count < 1 || bytes[count - 1] != '\n') throw new IOException("incomplete");
                        line = new String(bytes, 0, count, UTF_8);
                        events.add("line");
                    }
                    public void onAllDataRead() { events.add("end"); }
                    public void onError(Throwable t) { events.add("read:" + t.getMessage()); }
                });
                output.setWriteListener(new WriteListener() {
                    public void onWritePossible() throws IOException {
                        if (line == null) throw new IOException("no line");
                        if (!output.isReady()) return;
                        output.write(line.getBytes(UTF_8));
                        events.add("sent");
                    }
                    public void onError(Throwable t) { events.add("write:" + t.getMessage()); }
                });
            } catch (IOException e) {
                throw new UncheckedIOException(e);
            }
        }
        public void destroy() {
            try { link.close(); }
            catch (Exception e) { throw new IllegalStateException(e); }
        }
    }

    private Echo upgrade(Link link) throws Exception {
        var request = (HttpServletRequest) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[]{HttpServletRequest.class}, (proxy, method, args) -> {
                    assertEquals("upgrade", method.getName());
                    return ((Class<?>) args[0]).getDeclaredConstructor().newInstance();
                });
        var wrapper = new HttpServletRequestWrapper(request);
        HttpUpgradeHandler handler = wrapper.upgrade(Echo.class);
        handler.init(link);
        return assertInstanceOf(Echo.class, handler);
    }

    @Test void writeWaitsForReadinessAndDestroyClosesTheConnection() throws Exception {
        var link = new Link("日本\n");
        var handler = upgrade(link);
        link.input.deliver();
        link.output.deliver();
        assertEquals(0, link.output.data.size());
        link.output.writable = true;
        link.output.deliver();
        assertEquals("日本\n", link.output.data.toString(UTF_8));
        assertEquals(List.of("line", "end", "sent"), handler.events);
        HttpUpgradeHandler active = handler;
        active.destroy();
        assertTrue(link.closed);
    }

    @Test void truncatedInputAndMissingOutputReportSeparateFailures() throws Exception {
        var link = new Link("truncated");
        var handler = upgrade(link);
        link.input.deliver();
        link.output.writable = true;
        link.output.deliver();
        assertEquals(List.of("read:incomplete", "write:no line"), handler.events);
        assertEquals(0, link.output.data.size());
        handler.destroy();
    }
}
