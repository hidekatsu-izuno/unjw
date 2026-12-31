import jakarta.websocket.*;
import java.net.URI;
import java.nio.ByteBuffer;
import java.util.List;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;

public class WebSocketDeadlineProbe extends Endpoint {
    @Override public void onOpen(Session session, EndpointConfig config) {}
    @Override public void onError(Session session, Throwable error) {}

    static Session open(WebSocketContainer container, URI uri) throws Exception {
        var config = ClientEndpointConfig.Builder.create().preferredSubprotocols(List.of("probe")).build();
        return container.connectToServer(new WebSocketDeadlineProbe(), config, uri);
    }

    public static void main(String[] args) throws Exception {
        WebSocketContainer container = ContainerProvider.getWebSocketContainer();
        container.setAsyncSendTimeout(300);
        URI root = URI.create("ws://127.0.0.1:" + args[0]);
        Session first = open(container, root.resolve("/blocked"));
        Session second = open(container, root.resolve("/blocked"));
        Session live = open(container, root.resolve("/live"));
        if (first.getAsyncRemote().getSendTimeout() != 300) throw new AssertionError("default");
        var other = second.getAsyncRemote();
        other.setSendTimeout(500);
        if (other.getSendTimeout() != 500) throw new AssertionError("override");
        var bytes = ByteBuffer.allocate(8 * 1024 * 1024);
        var failed = first.getAsyncRemote().sendBinary(bytes.duplicate());
        var notified = new CompletableFuture<SendResult>();
        var count = new AtomicInteger();
        other.sendBinary(bytes.duplicate(), result -> {
            count.incrementAndGet();
            notified.complete(result);
        });
        var remote = live.getAsyncRemote();
        for (long millis : new long[] {3000, 0, -1, Long.MAX_VALUE}) {
            remote.setSendTimeout(millis);
            remote.sendText("ok").get(5, TimeUnit.SECONDS);
        }
        try {
            failed.get(7, TimeUnit.SECONDS);
            throw new AssertionError("blocked write succeeded");
        } catch (ExecutionException failure) {
            if (failure.getCause() == null) throw new AssertionError("no cause");
        }
        SendResult result = notified.get(7, TimeUnit.SECONDS);
        if (result.isOK() || result.getException() == null) throw new AssertionError("no error");
        remote.sendObject(Integer.valueOf(42)).get(5, TimeUnit.SECONDS);
        if (count.get() != 1) throw new AssertionError("duplicate notification");
        System.out.println("future / callback / unaffected session");
        live.close();
    }
}
