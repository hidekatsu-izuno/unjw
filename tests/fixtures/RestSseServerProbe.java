import jakarta.ws.rs.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.sse.*;
import java.util.*;
import java.util.concurrent.*;

public class RestSseServerProbe extends Application {
    static SeBootstrap.Instance live;
    static SseEventSink pending;
    static Sse service;
    static boolean rejected;
    static SseEventSink slow;

    public Set<Class<?>> getClasses() { return Set.of(Events.class); }
    public record Notice(String text) {}
    @jakarta.ws.rs.ext.Provider @Produces("application/notice")
    public static class NoticeWriter implements jakarta.ws.rs.ext.MessageBodyWriter<Notice> {
        public boolean isWriteable(Class<?> type, java.lang.reflect.Type generic,
                                   java.lang.annotation.Annotation[] annotations, MediaType media) {
            return type==Notice.class && type==generic;
        }
        public void writeTo(Notice data, Class<?> type, java.lang.reflect.Type generic,
                            java.lang.annotation.Annotation[] annotations, MediaType media,
                            MultivaluedMap<String,Object> headers,java.io.OutputStream output)
                            throws java.io.IOException {
            if (data.text()==null) throw new java.io.IOException("write failed");
            output.write(("custom "+data.text()).getBytes("UTF-8"));
        }
    }
    @Path("events")
    public static class Events {
        @GET @Produces(MediaType.SERVER_SENT_EVENTS)
        public void subscribe(@Context SseEventSink sink, @Context Sse sse) {
            service=sse;
            pending=sink;
            var event=sse.newEventBuilder().id("42").name("first").comment("hello")
                .reconnectDelay(17).data(String.class,"一\n二").build();
            if (!event.getType().equals(String.class) || !event.isReconnectDelaySet()
                || !event.getGenericType().equals(String.class)) throw new AssertionError();
            sink.send(event).toCompletableFuture().join();
        }
        @GET @Path("deny") @Produces(MediaType.SERVER_SENT_EVENTS)
        public void deny(@Context SseEventSink sink) {
            if (sink.isClosed()) throw new AssertionError();
            throw new ForbiddenException();
        }
        @GET @Path("after") @Produces(MediaType.SERVER_SENT_EVENTS)
        public void after(@Context SseEventSink sink, @Context Sse sse) {
            sink.send(sse.newEvent("started")).toCompletableFuture().join();
            throw new ForbiddenException();
        }
        @GET @Path("finish")
        public String finish() throws java.io.IOException {
            try {
                pending.send(service.newEventBuilder().id("bad\nid").data("x").build()).toCompletableFuture().join();
                throw new AssertionError("invalid ID");
            } catch (CompletionException expected) {}
            try {
                pending.send(notice(null)).toCompletableFuture().join();
                throw new AssertionError("writer failure");
            } catch (CompletionException expected) {}
            pending.send(notice("notice")).toCompletableFuture().join();
            pending.send(service.newEvent("last")).toCompletableFuture().join();
            pending.close();
            pending.close();
            if (!pending.isClosed()) throw new AssertionError();
            try {
                pending.send(service.newEvent("late"));
                throw new AssertionError();
            } catch (IllegalStateException expected) {}
            return "finished";
        }
        private OutboundSseEvent notice(String value) {
            return service.newEventBuilder().mediaType(MediaType.valueOf("application/notice"))
                .data(new GenericType<Notice>(Notice.class),new Notice(value)).build();
        }
        @GET @Path("large") @Produces(MediaType.SERVER_SENT_EVENTS)
        public void large(@Context SseEventSink sink, @Context Sse sse) throws java.io.IOException {
            sink.send(sse.newEvent("abcd".repeat(65536))).toCompletableFuture().join();
            sink.close();
        }
        @GET @Path("slow") @Produces(MediaType.SERVER_SENT_EVENTS)
        public void slowReader(@Context SseEventSink sink, @Context Sse sse) {
            slow=sink;
            sink.send(sse.newEvent("ready")).toCompletableFuture().join();
        }
        @GET @Path("stall")
        public String stall() {
            var event=service.newEvent("x".repeat(256*1024));
            try {
                for (int i=0;i<64;i++) slow.send(event).toCompletableFuture().join();
                return "unexpected";
            } catch (CompletionException expected) {
                return "closed="+slow.isClosed();
            }
        }
        @GET @Path("overflow")
        public String overflow() {
            try {
                pending.send(service.newEvent("x".repeat(2097153))).toCompletableFuture().join();
                return "unexpected";
            } catch (CompletionException expected) {
                rejected=pending.isClosed();
                return "closed="+rejected;
            }
        }
        @GET @Path("stop")
        public String stop() {
            live.stop().toCompletableFuture().join();
            return "stopped";
        }
    }
    public static void main(String[] args) throws Exception {
        var builder=SeBootstrap.Configuration.builder().host("127.0.0.1").port(0).rootPath("/api");
        if (args.length>0 && "tls".equals(args[0])) {
            var store=java.security.KeyStore.getInstance("PKCS12");
            var password="unjw-fixture".toCharArray();
            try (var in=RestSseServerProbe.class.getResourceAsStream("/server.p12")) {
                store.load(in,password);
            }
            var keys=javax.net.ssl.KeyManagerFactory.getInstance(javax.net.ssl.KeyManagerFactory.getDefaultAlgorithm());
            keys.init(store,password);
            var context=javax.net.ssl.SSLContext.getInstance("TLS");
            context.init(keys.getKeyManagers(),null,null);
            builder.protocol("HTTPS").sslContext(context);
        }
        var config=builder.build();
        live=SeBootstrap.start(new RestSseServerProbe(),config).toCompletableFuture().join();
        System.out.println(live.configuration().port());
        System.out.flush();
    }
}
