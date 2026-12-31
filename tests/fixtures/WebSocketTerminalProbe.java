import jakarta.websocket.*;
import java.net.URI;
import java.util.List;
import java.util.concurrent.CompletableFuture;

public class WebSocketTerminalProbe extends Endpoint {
    private final CompletableFuture<Integer> closed = new CompletableFuture<>();
    private int errors;
    private int closes;

    @Override public void onOpen(Session session, EndpointConfig config) {
        session.getUserProperties().put("alive", "yes");
    }

    @Override public void onError(Session session, Throwable error) {
        ++errors;
        if (error == null) throw new AssertionError();
        // A user error callback must not prevent the final close notification.
        throw new IllegalStateException("private-error-marker");
    }

    @Override public void onClose(Session session, CloseReason reason) {
        ++closes;
        if (session.isOpen() || !"yes".equals(session.getUserProperties().get("alive"))
                || errors != 1 || reason.getReasonPhrase().isEmpty()) {
            closed.completeExceptionally(new AssertionError("wrong terminal callback state"));
            return;
        }
        closed.complete(reason.getCloseCode().getCode());
    }

    public static void main(String[] args) throws Exception {
        var container = ContainerProvider.getWebSocketContainer();
        var config = ClientEndpointConfig.Builder.create().preferredSubprotocols(List.of("probe")).build();
        for (String path : List.of("/invalid", "/utf8")) {
            var endpoint = new WebSocketTerminalProbe();
            var uri = URI.create("ws://127.0.0.1:" + args[0] + path);
            var session = container.connectToServer(endpoint, config, uri);
            if (endpoint.closed.join() != 1006) throw new AssertionError("wrong close code");
            session.close();
            if (session.isOpen() || endpoint.errors != 1 || endpoint.closes != 1)
                throw new AssertionError("duplicate callback");
            try {
                session.getUserProperties();
                throw new AssertionError("still attached");
            } catch (IllegalStateException expected) {}
            System.out.println(path + " error close 1006");
        }
    }
}
