import jakarta.websocket.*;
import java.net.URI;
import java.nio.ByteBuffer;
import java.util.List;
import java.util.concurrent.CompletableFuture;

public class WebSocketClientProbe extends Endpoint {
    public static class Constructed extends WebSocketClientProbe {
        @Override public void onOpen(Session session, EndpointConfig config) {
            super.onOpen(session, config);
            session.getUserProperties().put("created", this);
        }
    }

    final CompletableFuture<String> done = new CompletableFuture<>();
    final StringBuilder events = new StringBuilder();
    boolean visibleOnOpen;

    abstract static class Receiver<T> implements MessageHandler.Whole<T> {}
    final class TextReceiver extends Receiver<String> {
        @Override public void onMessage(String value) { events.append('|').append(value); }
    }
    static final class Pair implements MessageHandler.Whole<String>, MessageHandler.Partial<byte[]> {
        @Override public void onMessage(String value) { throw new AssertionError(); }
        @Override public void onMessage(byte[] value, boolean last) { throw new AssertionError(); }
    }

    @Override public void onOpen(Session session, EndpointConfig config) {
        visibleOnOpen = session.getOpenSessions().contains(session);
        events.append(session.getNegotiatedSubprotocol()).append('|').append(session.isOpen());
        events.append('|').append(session.getUserProperties().get("key"));
        session.addMessageHandler(PongMessage.class, (MessageHandler.Whole<PongMessage>) value ->
                events.append("|pong=").append(value.getApplicationData().get()));
        var pair = new Pair();
        session.addMessageHandler(pair);
        session.removeMessageHandler(pair);
        session.addMessageHandler(new TextReceiver());
        try {
            session.addMessageHandler(new TextReceiver());
            throw new AssertionError("duplicate receiver");
        } catch (IllegalStateException expected) {}
        session.addMessageHandler(ByteBuffer.class, (MessageHandler.Whole<ByteBuffer>) value -> {
            events.append('|').append(value.remaining());
            while (value.hasRemaining()) events.append(',').append(value.get() & 255);
        });
    }

    @Override public void onClose(Session session, CloseReason reason) {
        if (session.getId() == null || session.getUserProperties() == null) {
            done.completeExceptionally(new AssertionError("session detached before onClose"));
            return;
        }
        done.complete(events.append('|').append(reason.getCloseCode().getCode())
                .append('|').append(reason.getReasonPhrase()).toString());
    }

    @Override public void onError(Session session, Throwable error) {
        done.completeExceptionally(error);
    }

    public static class ClientState {
        final CompletableFuture<String> done = new CompletableFuture<>();
        String state;
        @OnMessage public void inherited(PongMessage pong) { throw new AssertionError(); }
    }

    @ClientEndpoint(subprotocols = {"first", "probe"})
    public static class Annotated extends ClientState {
        static volatile Annotated opened;
        @Override public void inherited(PongMessage pong) { throw new AssertionError(); }

        @OnOpen public void open(EndpointConfig config, Session session) throws java.io.IOException {
            state = session.getNegotiatedSubprotocol();
            opened = this;
            session.getBasicRemote().sendText("ready");
        }
        @OnMessage(maxMessageSize = 16)
        public String message(String value, Session session) {
            state += "|" + value;
            return value + "!";
        }
        @OnMessage(maxMessageSize = 1) public void part(byte[] value, boolean last) {
            for (byte b : value) state += "," + (b & 255);
            if (last) state += "|end";
        }
        @OnClose public void close(CloseReason reason) {
            done.complete(state + "|" + reason.getCloseCode().getCode());
        }
        @OnError public void error(Throwable t) { done.completeExceptionally(t); }
    }

    @ClientEndpoint(subprotocols = {"probe"})
    public static class ByteLimit {
        final CompletableFuture<Integer> closed = new CompletableFuture<>();
        @OnOpen public void start(Session s) throws java.io.IOException {
            s.setMaxTextMessageBufferSize(1024);
            s.getBasicRemote().sendText("ready");
        }
        @OnMessage(maxMessageSize = 7) public String message(String s) { return s; }
        @OnClose public void close(CloseReason reason) { closed.complete(reason.getCloseCode().getCode()); }
        @OnError public void error(Throwable e) { closed.completeExceptionally(e); }
    }

    @ClientEndpoint(subprotocols = {"probe"})
    public static class Numbers {
        final CompletableFuture<Integer> closed = new CompletableFuture<>();
        @OnOpen public void start(Session s) throws java.io.IOException {
            s.getBasicRemote().sendText("ready");
        }
        @OnMessage public long number(Integer n) { return n.longValue() + 1; }
        @OnError public void error(Session s, Throwable e) throws java.io.IOException {
            if (e instanceof DecodeException problem) s.getBasicRemote().sendText("bad:" + problem.getText());
            else closed.completeExceptionally(e);
        }
        @OnClose public void close(CloseReason reason) { closed.complete(reason.getCloseCode().getCode()); }
    }

    @ClientEndpoint(subprotocols = {"probe"})
    public static class Flags {
        final CompletableFuture<Integer> closed = new CompletableFuture<>();
        @OnOpen public void start(Session s) throws java.io.IOException {
            s.getBasicRemote().sendText("ready");
        }
        @OnMessage public Boolean invert(boolean b) { return !b; }
        @OnClose public void close(CloseReason reason) { closed.complete(reason.getCloseCode().getCode()); }
        @OnError public void error(Throwable e) { closed.completeExceptionally(e); }
    }

    static String readText(java.io.Reader in) throws java.io.IOException {
        var text = new StringBuilder();
        for (int ch; (ch = in.read()) != -1;) text.append((char) ch);
        return text.toString();
    }

    @ClientEndpoint(subprotocols = {"probe"})
    public static class Streams {
        final CompletableFuture<Integer> closed = new CompletableFuture<>();
        @OnOpen public void start(Session s) throws java.io.IOException {
            s.getBasicRemote().sendText("ready");
        }
        @OnMessage
        public String text(java.io.Reader in) throws java.io.IOException { return readText(in); }
        @OnMessage
        public byte[] binary(java.io.InputStream in) throws java.io.IOException { return in.readAllBytes(); }
        @OnClose public void close(CloseReason reason) { closed.complete(reason.getCloseCode().getCode()); }
        @OnError public void error(Throwable e) { closed.completeExceptionally(e); }
    }

    // OnMessage.maxMessageSize does not apply to these parameter types.
    @ClientEndpoint(subprotocols = {"probe"})
    public static class LimitedStreams extends Streams {
        @Override @OnOpen public void start(Session s) throws java.io.IOException { super.start(s); }
        @Override @OnMessage(maxMessageSize = 1)
        public String text(java.io.Reader in) throws java.io.IOException { return super.text(in); }
        @Override @OnMessage(maxMessageSize = 1)
        public byte[] binary(java.io.InputStream in) throws java.io.IOException { return super.binary(in); }
        @Override @OnClose public void close(CloseReason reason) { super.close(reason); }
        @Override @OnError public void error(Throwable e) { super.error(e); }
    }

    static class StreamEndpoint extends Endpoint {
        final CompletableFuture<Integer> closed = new CompletableFuture<>();
        @Override public void onOpen(Session session, EndpointConfig config) {
            session.addMessageHandler(java.io.Reader.class, (MessageHandler.Whole<java.io.Reader>) in -> {
                try { session.getBasicRemote().sendText(readText(in)); }
                catch (java.io.IOException e) { closed.completeExceptionally(e); }
            });
            session.addMessageHandler(new MessageHandler.Whole<java.io.InputStream>() {
                public void onMessage(java.io.InputStream in) {
                    try { session.getBasicRemote().sendObject(in.readAllBytes()); }
                    catch (Exception e) { closed.completeExceptionally(e); }
                }
            });
            try { session.getBasicRemote().sendText("ready"); }
            catch (java.io.IOException e) { closed.completeExceptionally(e); }
        }
        @Override public void onClose(Session s, CloseReason r) { closed.complete(r.getCloseCode().getCode()); }
        @Override public void onError(Session s, Throwable e) { closed.completeExceptionally(e); }
    }

    static class Switching extends Endpoint implements MessageHandler.Partial<byte[]> {
        Session session;
        final CompletableFuture<String> done = new CompletableFuture<>();
        final StringBuilder trace = new StringBuilder();
        public void onOpen(Session s, EndpointConfig config) {
            session = s;
            s.addMessageHandler(byte[].class, this);
            s.addMessageHandler(PongMessage.class, (MessageHandler.Whole<PongMessage>) p -> trace.append("pong"));
        }
        public void onMessage(byte[] part, boolean last) {
            trace.append(last ? "last" : "first").append(part[0]);
            if (!last) {
                session.removeMessageHandler(this);
                session.addMessageHandler(ByteBuffer.class, (MessageHandler.Whole<ByteBuffer>) b ->
                        trace.append("next").append(b.get()));
            }
        }
        public void onClose(Session s, CloseReason reason) { done.complete(trace.toString()); }
        public void onError(Session s, Throwable error) { done.completeExceptionally(error); }
    }

    public static void main(String[] args) throws Exception {
        var client = new WebSocketClientProbe();
        var config = ClientEndpointConfig.Builder.create()
                .preferredSubprotocols(List.of("first", "probe")).build();
        config.getUserProperties().put("key", "value");
        var container = ContainerProvider.getWebSocketContainer();
        var uri = URI.create("ws://127.0.0.1:" + args[0] + "/jakarta?a=a%26b&a=c+d&k");
        var session = container.connectToServer(client, config, uri);
        if (session.getId() == null || session.getContainer() != container
                || session.getMessageHandlers().size() != 3) throw new AssertionError();
        // Tomcat 11.0.27 reports null for client request URIs.
        if (args.length == 2 && args[1].equals("unjw")) {
            if (!client.visibleOnOpen) throw new AssertionError("session missing from onOpen");
            if (!uri.equals(session.getRequestURI()) || !uri.getRawQuery().equals(session.getQueryString()))
                throw new AssertionError("missing query");
            var params = session.getRequestParameterMap();
            if (!List.of("a&b", "c d").equals(params.get("a")) || !List.of("").equals(params.get("k")))
                throw new AssertionError(params);
            try { params.get("a").add("bad"); throw new AssertionError(); }
            catch (UnsupportedOperationException expected) {}
            try { params.clear(); throw new AssertionError(); }
            catch (UnsupportedOperationException expected) {}
        }
        var snapshot = session.getOpenSessions();
        if (snapshot.size() != 1 || !snapshot.contains(session)) throw new AssertionError();
        session.getBasicRemote().sendText("hello");
        session.getBasicRemote().sendObject(42);
        session.getBasicRemote().sendObject(new byte[] {3, 4});
        Object unknown = new Object();
        try {
            session.getBasicRemote().sendObject(unknown);
            throw new AssertionError("missing EncodeException");
        } catch (EncodeException expected) {
            if (expected.getObject() != unknown) throw new AssertionError();
        }
        if (session.getAsyncRemote().sendText("async").get() != null) throw new AssertionError();
        var sent = new CompletableFuture<Boolean>();
        session.getAsyncRemote().sendBinary(ByteBuffer.wrap(new byte[] {1, 2}),
                result -> sent.complete(result.isOK() && result.getException() == null));
        if (!sent.join()) throw new AssertionError();
        var basic = session.getBasicRemote();
        basic.getSendStream().close();
        basic.getSendWriter().close();
        try (var out = basic.getSendStream()) { out.write(new byte[0]); }
        try (var out = basic.getSendWriter()) { out.write(""); }
        try (var out = basic.getSendStream()) {
            try {
                basic.sendText("mixed");
                throw new AssertionError("overlapping messages");
            } catch (IllegalStateException expected) {}
            out.write(255);
            out.write(new byte[] {0, 1, 2, 3}, 1, 2);
            out.flush();
            out.write(new byte[9000]);
        }
        try (var out = basic.getSendWriter()) {
            out.write("start");
            out.flush();
            // Tomcat 11.0.27 rejects a valid pair split across its 8192-char buffer.
            out.write("x".repeat(8191));
            if (args.length == 1) out.flush();
            out.write("😀");
            out.append('終');
        }
        var async = session.getAsyncRemote();
        if (basic.getBatchingAllowed() || async.getBatchingAllowed()) throw new AssertionError();
        basic.setBatchingAllowed(true);
        if (!async.getBatchingAllowed()) throw new AssertionError("shared batching");
        basic.sendText("batch1");
        async.sendText("batch2").get();
        async.flushBatch();
        basic.sendBinary(ByteBuffer.wrap(new byte[9000]));
        basic.sendText("batch3");
        async.setBatchingAllowed(false);
        if (basic.getBatchingAllowed()) throw new AssertionError("disable batching");
        basic.flushBatch();
        basic.sendText("after");
        System.out.println(client.done.join());
        if (!snapshot.contains(session) || session.isOpen()) throw new AssertionError("not a snapshot");
        session.close();
        try {
            session.getBasicRemote();
            throw new AssertionError("closed session");
        } catch (IllegalStateException expected) {}
        for (String path : new String[]{"text-limit", "binary-limit"}) {
            var dest = URI.create("ws://127.0.0.1:" + args[0] + "/" + path);
            var small = container.connectToServer(Constructed.class, config, dest);
            var limited = (Constructed) small.getUserProperties().get("created");
            small.setMaxTextMessageBufferSize(2);
            small.setMaxBinaryMessageBufferSize(2);
            small.getBasicRemote().sendText("ready");
            String result = limited.done.join();
            if (!result.contains("|1009|")) throw new AssertionError(result);
            System.out.println(path + " 1009");
        }
        var target = URI.create("ws://127.0.0.1:" + args[0] + "/annotated");
        for (int i = 0; i < 2; ++i) {
            var instance = new Annotated();
            Annotated.opened = null;
            if (i == 0) container.connectToServer(instance, target);
            else container.connectToServer(Annotated.class, target);
            var actual = Annotated.opened;
            if (i == 0 && actual != instance) throw new AssertionError();
            System.out.println(actual.done.join());
        }
        if (args.length == 2) {
            var switching = new Switching();
            container.connectToServer(switching, config, uri.resolve("/switch"));
            switching.session.getBasicRemote().sendText("ready");
            if (!"first1ponglast2next3".equals(switching.done.join()))
                throw new AssertionError(switching.trace.toString());
            var bytes = new ByteLimit();
            container.connectToServer(bytes, URI.create("ws://127.0.0.1:" + args[0] + "/byte-limit"));
            if (bytes.closed.join() != 1009) throw new AssertionError("UTF-8 message limit");
        }
        var numbers = new Numbers();
        container.connectToServer(numbers, uri.resolve("/numbers"));
        if (numbers.closed.join() != 1000) throw new AssertionError("numbers");
        var flags = new Flags();
        container.connectToServer(flags, uri.resolve("/flags"));
        if (flags.closed.join() != 1000) throw new AssertionError("flags");
        Streams streams = args.length == 2 ? new LimitedStreams() : new Streams();
        container.connectToServer(streams, uri.resolve("/streams"));
        if (streams.closed.join() != 1000) throw new AssertionError("streams");
        var programmatic = new StreamEndpoint();
        container.connectToServer(programmatic, config, uri.resolve("/streams"));
        if (programmatic.closed.join() != 1000) throw new AssertionError("stream handlers");
        var idle = new WebSocketClientProbe();
        container.setDefaultMaxSessionIdleTimeout(20000);
        var connection = container.connectToServer(idle, config,
                URI.create("ws://127.0.0.1:" + args[0] + "/idle"));
        if (connection.getMaxIdleTimeout() != 20000) throw new AssertionError();
        connection.setMaxIdleTimeout(0);
        connection.setMaxIdleTimeout(500);
        connection.getBasicRemote().sendText("ready");
        String closed = idle.done.join();
        if (!closed.contains("|1006|")) throw new AssertionError(closed);
        System.out.println("idle 1006");
    }
}
