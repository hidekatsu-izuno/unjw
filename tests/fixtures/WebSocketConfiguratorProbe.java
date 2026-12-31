import jakarta.websocket.*;
import java.net.URI;
import java.util.List;
import java.util.Map;

public class WebSocketConfiguratorProbe extends Endpoint {
    public static class Policy extends ClientEndpointConfig.Configurator {
        private int state;
        @Override public void beforeRequest(Map<String,List<String>> headers) {
            if (state++ != 0) throw new AssertionError();
            if (!List.of("initial").equals(headers.get("Sec-WebSocket-Protocol"))) throw new AssertionError();
            headers.put("Sec-WebSocket-Protocol", List.of("probe"));
            headers.put("X-Probe", List.of("configured"));
        }
        @Override public void afterResponse(HandshakeResponse response) {
            if (state++ != 1) throw new AssertionError();
            var headers = response.getHeaders();
            if (!List.of("one", "two").equals(headers.get("X-REPLY"))) throw new AssertionError(headers);
        }
    }

    public static class MissingConstructor extends ClientEndpointConfig.Configurator {
        public MissingConstructor(int value) {}
    }
    public static class Broken extends ClientEndpointConfig.Configurator {
        public Broken() { throw new IllegalStateException(); }
    }
    @ClientEndpoint(configurator=MissingConstructor.class)
    public static class IncompleteClient {}
    @ClientEndpoint(configurator=Broken.class)
    public static class BrokenClient {}

    static void rejected(WebSocketContainer container, Class<?> type, URI uri) throws Exception {
        try {
            container.connectToServer(type, uri);
            throw new AssertionError("accepted invalid configurator");
        } catch (DeploymentException expected) {
            if (type == BrokenClient.class) {
                Throwable cause = expected;
                while (cause.getCause() != null) cause = cause.getCause();
                if (!(cause instanceof IllegalStateException)) throw new AssertionError(expected);
            }
            System.out.println("deployment failed");
        }
    }

    static void check(EndpointConfig config) {
        var policy = (Policy) ((ClientEndpointConfig)config).getConfigurator();
        if (policy.state != 2) throw new AssertionError();
        if (!List.of("initial").equals(((ClientEndpointConfig)config).getPreferredSubprotocols()))
            throw new AssertionError("changed endpoint configuration");
        System.out.println("before response open");
    }

    @ClientEndpoint(configurator=Policy.class, subprotocols={"initial"})
    public static class Client {
        @OnOpen public void open(EndpointConfig config) { check(config); }
    }

    @Override public void onOpen(Session session, EndpointConfig config) { check(config); }

    public static void main(String[] args) throws Exception {
        var container = ContainerProvider.getWebSocketContainer();
        var uri = URI.create("ws://127.0.0.1:" + args[0] + "/configured");
        rejected(container, IncompleteClient.class, uri);
        rejected(container, BrokenClient.class, uri);
        var denied = new Policy();
        var denyConfig = ClientEndpointConfig.Builder.create().preferredSubprotocols(List.of("initial"))
            .configurator(denied).build();
        try {
            container.connectToServer(new WebSocketConfiguratorProbe(), denyConfig, uri.resolve("/denied"));
            throw new AssertionError("HTTP 403 accepted");
        } catch (DeploymentException | java.io.IOException failure) {
            if (args.length == 1) {
                if (!(failure instanceof DeploymentException)) throw new AssertionError(failure);
            } else if (!(failure instanceof java.net.http.WebSocketHandshakeException h)
                    || h.getResponse().statusCode() != 403) {
                throw new AssertionError(failure);
            }
            if (denied.state != 1) throw new AssertionError("unexpected afterResponse");
            System.out.println("denied before open");
        }
        var config = ClientEndpointConfig.Builder.create().preferredSubprotocols(List.of("initial"))
            .configurator(new Policy()).build();
        container.connectToServer(new WebSocketConfiguratorProbe(), config, uri).close();
        container.connectToServer(Client.class, uri).close();
        container.connectToServer(new Client(), uri).close();
    }
}
