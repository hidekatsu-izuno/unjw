import jakarta.websocket.*;
import java.io.*;
import java.net.URI;
import java.nio.ByteBuffer;
import java.util.List;
import java.util.concurrent.*;

public class WebSocketCodecProbe {
    static class Note {
        final String value;
        Note(String value) { this.value = value; }
    }
    static final class Child extends Note { Child(String value) { super(value); } }
    static class Packet {}
    static class Words {}
    static class Bytes {}

    public abstract static class TextBase<T> implements Encoder.Text<T> {}
    public static class Notes extends TextBase<Note> {
        private boolean active;
        private int count;
        static volatile CompletableFuture<Integer> destroyed;
        static volatile boolean notified;
        public void init(EndpointConfig config) {
            if (active || !config.getEncoders().contains(Notes.class)) throw new AssertionError();
            notified = false;
            active = true;
        }
        public String encode(Note n) throws EncodeException {
            if (!active) throw new AssertionError();
            if (n.value == null) throw new EncodeException(n,"missing");
            return ++count + ":" + n.value;
        }
        public void destroy() {
            if (!active) throw new AssertionError();
            active = false;
            destroyed.complete(notified ? count : -1);
        }
    }
    public static class Packets implements Encoder.Binary<Packet> {
        public ByteBuffer encode(Packet p) { return ByteBuffer.wrap(new byte[]{0, -1, 2}); }
    }
    public static class Wording implements Encoder.TextStream<Words> {
        public void encode(Words w, Writer out) throws IOException { out.write("a"); out.write("あ"); }
    }
    public static class Raw implements Encoder.BinaryStream<Bytes> {
        public void encode(Bytes b, OutputStream out) throws IOException { out.write(12); out.write(254); }
    }
    public static class Unused implements Encoder.Text<Note> {
        public Unused() { throw new AssertionError("unregistered"); }
        public String encode(Note n) { throw new AssertionError(); }
    }

    public static class Skip implements Decoder.Text<Note> {
        static boolean tried;
        public boolean willDecode(String text) { tried=true; return false; }
        public Note decode(String text) { throw new AssertionError("rejected decoder"); }
    }
    public static class Parse implements Decoder.Text<Note> {
        boolean active;
        public void init(EndpointConfig config) { active=true; }
        public boolean willDecode(String text) { return active && Skip.tried; }
        public Note decode(String text) throws DecodeException {
            if ("bad".equals(text)) throw new DecodeException(text, "private-message-marker");
            return new Note("parsed-" + text);
        }
        public void destroy() { active=false; }
    }
    public static class FromBytes implements Decoder.Binary<Packet> {
        public boolean willDecode(ByteBuffer in) { return in.remaining() == 3; }
        public Packet decode(ByteBuffer in) {
            if (in.get() != 0 || in.get() != -1 || in.get() != 2) throw new AssertionError();
            return new Packet();
        }
    }
    public static class ReadWords implements Decoder.TextStream<Words> {
        public Words decode(Reader in) throws IOException {
            if (in.read()!='x' || in.read()!='あ' || in.read()!=-1) throw new AssertionError();
            return new Words();
        }
    }
    public static class ReadBytes implements Decoder.BinaryStream<Bytes> {
        public Bytes decode(InputStream in) throws IOException {
            if (in.read()!=255 || in.read()!=1 || in.read()!=-1) throw new AssertionError();
            return new Bytes();
        }
    }
    public static class Mixed implements MessageHandler.Whole<Words>, MessageHandler.Partial<byte[]> {
        public void onMessage(Words words) { throw new AssertionError("removed"); }
        public void onMessage(byte[] fragment, boolean last) { throw new AssertionError("removed"); }
    }
    public static class Client extends Endpoint {
        final CompletableFuture<Integer> closed = new CompletableFuture<>();
        public void onOpen(Session session, EndpointConfig config) {}
        public void onClose(Session session, CloseReason reason) { Notes.notified = true; closed.complete(reason.getCloseCode().getCode()); }
        public void onError(Session session, Throwable error) { closed.completeExceptionally(error); }
    }

    @ClientEndpoint(subprotocols={"probe"}, encoders={Notes.class, Packets.class},
            decoders={Skip.class, Parse.class, FromBytes.class})
    public static class Annotated {
        final CompletableFuture<Integer> closed = new CompletableFuture<>();
        @OnOpen public void start(Session s) throws IOException { s.getBasicRemote().sendText("ready"); }
        @OnMessage public Note answer(Note note) { return new Child(note.value); }
        @OnMessage public Packet packet(Packet packet) { return packet; }
        @OnClose public void close(CloseReason r) { Notes.notified = true; closed.complete(r.getCloseCode().getCode()); }
        @OnError public void error(Throwable e) { closed.completeExceptionally(e); }
    }
    @ClientEndpoint(subprotocols={"probe"}, decoders={Skip.class, Parse.class})
    public static class NoErrorHandler {
        final CompletableFuture<Integer> closed = new CompletableFuture<>();
        @OnOpen public void start(Session s) throws IOException { s.getBasicRemote().sendText("ready"); }
        @OnMessage public String answer(Note note) { return note.value; }
        @OnClose public void close(CloseReason r) { closed.complete(r.getCloseCode().getCode()); }
    }

    public static class ErrorHandler extends Client {
        int calls;
        @Override public void onError(Session session, Throwable error) {
            if (++calls != 1 || !(error instanceof DecodeException)) closed.completeExceptionally(error);
            throw new IllegalStateException("private-message-marker");
        }
    }

    public static void main(String[] args) throws Exception {
        var config = ClientEndpointConfig.Builder.create().preferredSubprotocols(List.of("probe"))
                .encoders(List.of(Notes.class, Packets.class, Wording.class, Raw.class)).build();
        var container = ContainerProvider.getWebSocketContainer();
        var uri = URI.create("ws://127.0.0.1:" + args[0] + "/codecs");
        Notes.destroyed = new CompletableFuture<>();
        var client = new Client();
        var s = container.connectToServer(client,config,uri);
        var basic = s.getBasicRemote();
        var async = s.getAsyncRemote();
        basic.sendObject(new Child("one"));
        async.sendObject(new Note("two")).get();
        var bad = new Note(null);
        try { basic.sendObject(bad); throw new AssertionError(); }
        catch (EncodeException e) { if (e.getObject() != bad) throw new AssertionError(); }
        try { async.sendObject(bad).get(); throw new AssertionError(); }
        catch (ExecutionException e) { if (!(e.getCause() instanceof EncodeException)) throw e; }
        var failed = new CompletableFuture<Boolean>();
        async.sendObject(bad, r -> failed.complete(!r.isOK() && r.getException() instanceof EncodeException));
        if (!failed.join()) throw new AssertionError();
        basic.sendObject(new Packet());
        basic.sendObject(new Words());
        basic.sendObject(new Bytes());
        basic.sendText("end");
        System.out.println("basic " + client.closed.join() + "/" + Notes.destroyed.join());
        Notes.destroyed = new CompletableFuture<>();
        var annotated = new Annotated();
        container.connectToServer(annotated, uri.resolve("/codec-reply"));
        System.out.println("reply " + annotated.closed.join() + "/" + Notes.destroyed.join());
        var streams = new Client();
        var streamConfig = ClientEndpointConfig.Builder.create().preferredSubprotocols(List.of("probe"))
                .decoders(List.of(ReadWords.class, ReadBytes.class))
                .encoders(List.of(Wording.class, Raw.class)).build();
        var session = container.connectToServer(streams,streamConfig,uri.resolve("/codec-streams"));
        if (args.length == 2 && args[1].equals("unjw")) {
            // Tomcat exposes a wrapper here and rejects removal by the original object.
            var mixed = new Mixed();
            session.addMessageHandler(mixed);
            if (!session.getMessageHandlers().contains(mixed)) throw new AssertionError();
            try {
                session.addMessageHandler(byte[].class, (MessageHandler.Partial<byte[]>) (b,last) -> {});
                throw new AssertionError();
            } catch (IllegalStateException expected) {}
            session.removeMessageHandler(mixed);
            if (!session.getMessageHandlers().isEmpty()) throw new AssertionError();
            MessageHandler.Whole<Words> first = w -> {};
            session.addMessageHandler(Words.class, first);
            try { session.addMessageHandler(mixed); throw new AssertionError(); }
            catch (IllegalStateException expected) {}
            session.removeMessageHandler(first);
            if (!session.getMessageHandlers().isEmpty()) throw new AssertionError();
        }
        session.addMessageHandler(Words.class, (MessageHandler.Whole<Words>) words -> {
            try { session.getBasicRemote().sendObject(words); }
            catch (Exception e) { streams.closed.completeExceptionally(e); }
        });
        session.addMessageHandler(new MessageHandler.Whole<Bytes>() {
            public void onMessage(Bytes bytes) {
                try { session.getBasicRemote().sendObject(bytes); }
                catch (Exception e) { streams.closed.completeExceptionally(e); }
            }
        });
        session.getBasicRemote().sendText("ready");
        System.out.println("streams " + streams.closed.join());
        if (args.length == 2) {
            var missing = new NoErrorHandler();
            container.connectToServer(missing, uri.resolve("/decoder-error"));
            if (missing.closed.join() != 1000) throw new AssertionError();
            var failing = new ErrorHandler();
            var errorConfig = ClientEndpointConfig.Builder.create().preferredSubprotocols(List.of("probe"))
                    .decoders(List.of(Skip.class, Parse.class)).build();
            var errors = container.connectToServer(failing, errorConfig, uri.resolve("/decoder-error"));
            errors.addMessageHandler(Note.class, (MessageHandler.Whole<Note>) note -> {
                try { errors.getBasicRemote().sendText(note.value); }
                catch (IOException e) { failing.closed.completeExceptionally(e); }
            });
            errors.getBasicRemote().sendText("ready");
            if (failing.closed.join() != 1000 || failing.calls != 1) throw new AssertionError();
        }
    }
}
