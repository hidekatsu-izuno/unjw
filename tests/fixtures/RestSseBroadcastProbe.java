import jakarta.ws.rs.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.sse.*;
import java.util.*;
import java.util.concurrent.*;

public class RestSseBroadcastProbe extends Application {
    static SeBootstrap.Instance live;
    static SseBroadcaster broadcast;
    static Sse service;
    static int closed;
    static int errors;
    public Set<Class<?>> getClasses() { return Set.of(Feed.class); }

    @Path("feed")
    public static class Feed {
        @GET @Produces(MediaType.SERVER_SENT_EVENTS)
        public void subscribe(@Context Sse sse,@Context SseEventSink sink) {
            if (broadcast==null) {
                service=sse;
                broadcast=sse.newBroadcaster();
                broadcast.onClose(s -> closed++);
                broadcast.onError((s,e) -> errors++);
            }
            broadcast.register(sink);
            sink.send(sse.newEvent("ready")).toCompletableFuture().join();
        }
        @GET @Path("publish")
        public String publish() {
            broadcast.broadcast(service.newEvent("notice","hello")).toCompletableFuture().join();
            broadcast.close();
            broadcast.close();
            try {
                broadcast.broadcast(service.newEvent("late"));
                throw new AssertionError();
            } catch (IllegalStateException expected) {}
            return closed+":"+errors;
        }
        @GET @Path("stop")
        public String stop() {
            live.stop().toCompletableFuture().join();
            return "stopped";
        }
    }
    public static void main(String[] args) {
        var config=SeBootstrap.Configuration.builder().host("127.0.0.1").port(0).rootPath("/api").build();
        live=SeBootstrap.start(new RestSseBroadcastProbe(),config).toCompletableFuture().join();
        System.out.println(live.configuration().port());
        System.out.flush();
    }
}
