import jakarta.websocket.*;
import java.net.URI;
import java.util.List;

public class WebSocketOpeningFailureProbe extends Endpoint {
    private Session opened;
    private final RuntimeException failure = new IllegalStateException("private-opening-marker");
    private final StringBuilder events = new StringBuilder();

    @Override public void onOpen(Session session, EndpointConfig config) {
        opened = session;
        session.getUserProperties().put("opening", "yes");
        events.append("open");
        throw failure;
    }

    @Override public void onError(Session session, Throwable error) {
        if (error == failure && session == opened) events.append(" error");
    }

    @Override public void onClose(Session session, CloseReason reason) {
        if (session == opened && "yes".equals(session.getUserProperties().get("opening")))
            events.append(" close ").append(reason.getCloseCode().getCode());
    }

    public static void main(String[] args) throws Exception {
        var endpoint = new WebSocketOpeningFailureProbe();
        var container = ContainerProvider.getWebSocketContainer();
        var config = ClientEndpointConfig.Builder.create().preferredSubprotocols(List.of("probe")).build();
        var uri = URI.create("ws://127.0.0.1:" + args[0] + "/opening-failure");
        try {
            container.connectToServer(endpoint, config, uri);
            throw new AssertionError("connection should have failed");
        } catch (DeploymentException expected) {
            if (expected.getCause() != endpoint.failure) throw new AssertionError(expected);
        }
        if (endpoint.opened.isOpen()) throw new AssertionError("open after failed deployment");
        endpoint.opened.close();
        System.out.println(endpoint.events);
    }
}
