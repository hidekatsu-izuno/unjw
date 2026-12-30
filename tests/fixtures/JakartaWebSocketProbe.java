import jakarta.websocket.*;
import jakarta.websocket.CloseReason.CloseCodes;
import java.nio.ByteBuffer;
import java.util.ArrayList;

@ClientEndpoint(subprotocols = {"chat", "v2"})
public class JakartaWebSocketProbe {
    public static class NullProvider extends ContainerProvider {
        @Override protected WebSocketContainer getContainer() {
            System.out.println("provider called");
            return null;
        }
    }

    public static void main(String[] args) {
        var endpoint = JakartaWebSocketProbe.class.getAnnotation(ClientEndpoint.class);
        System.out.println(endpoint.subprotocols()[1]);
        System.out.println(endpoint.encoders().length + ":" + endpoint.decoders().length);
        System.out.println(endpoint.configurator() == ClientEndpointConfig.Configurator.class);
        for (CloseCodes code : CloseCodes.values()) {
            System.out.println(code.name() + ":" + code.getCode() + ":" +
                    (CloseCodes.getCloseCode(code.getCode()) == code));
        }
        System.out.println(new CloseReason(CloseCodes.getCloseCode(1014), ""));
        System.out.println(new CloseReason(CloseCodes.getCloseCode(4999), "end"));
        System.out.println(new CloseReason(CloseCodes.NORMAL_CLOSURE, "終".repeat(41)));
        try {
            new CloseReason(CloseCodes.NORMAL_CLOSURE, "終".repeat(42));
        } catch (IllegalArgumentException e) {
            System.out.println("too long");
        }
        try {
            CloseCodes.getCloseCode(5000);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }

        var protocols = new ArrayList<String>();
        protocols.add("chat");
        var builder = ClientEndpointConfig.Builder.create().preferredSubprotocols(protocols);
        var config = builder.build();
        config.getUserProperties().put("key", 5);
        protocols.add("v2");
        System.out.println(config.getPreferredSubprotocols().size());
        System.out.println(config.getUserProperties().get("key"));
        System.out.println(builder.build().getUserProperties().isEmpty());
        System.out.println(config.getConfigurator() != null);
        System.out.println(config.getSSLContext() == null);
        System.out.println(builder.preferredSubprotocols(null).build().getPreferredSubprotocols().isEmpty());
        try {
            config.getPreferredSubprotocols().add("other");
        } catch (UnsupportedOperationException e) {
            System.out.println("immutable");
        }

        var cause = new DeploymentException("failed");
        var decode = new DecodeException("text", "decode", cause);
        System.out.println(decode.getText() + ":" + decode.getMessage() + ":" + (decode.getCause() == cause));
        var buffer = ByteBuffer.allocate(8);
        System.out.println(new DecodeException(buffer, "binary").getBytes() == buffer);
        System.out.println(new EncodeException(buffer, "encode", cause).getObject() == buffer);
        System.out.println(new SessionException("session", cause, null).getCause() == cause);
        var result = new SendResult(null, cause);
        System.out.println(result.isOK() + ":" + (result.getException() == cause));
        System.out.println(new SendResult((Session)null).isOK());

        if (args.length == 0) return; // Built-in container has its own comparison.
        try {
            ContainerProvider.getWebSocketContainer();
        } catch (RuntimeException e) {
            System.out.println(e.getMessage());
        }
    }
}
