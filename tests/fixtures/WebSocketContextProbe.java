import jakarta.websocket.*;
import java.io.IOException;
import java.net.URI;
import java.security.KeyStore;
import java.security.cert.CertificateFactory;
import java.util.List;
import java.util.concurrent.CompletableFuture;
import javax.net.ssl.SSLContext;
import javax.net.ssl.TrustManagerFactory;

public class WebSocketContextProbe extends Endpoint {
    final CompletableFuture<Integer> closed = new CompletableFuture<>();
    public void onOpen(Session session, EndpointConfig config) {}
    public void onClose(Session session, CloseReason reason) {
        closed.complete(reason.getCloseCode().getCode());
    }
    public void onError(Session session, Throwable failure) {
        closed.completeExceptionally(failure);
    }

    public static void main(String[] args) throws Exception {
        KeyStore anchors = KeyStore.getInstance("PKCS12");
        anchors.load(null, null);
        try (var in = WebSocketContextProbe.class.getResourceAsStream("/peer.pem")) {
            anchors.setCertificateEntry("peer", CertificateFactory.getInstance("X.509").generateCertificate(in));
        }
        var trust = TrustManagerFactory.getInstance("PKIX");
        trust.init(anchors);
        var context = SSLContext.getInstance("TLS");
        context.init(null, trust.getTrustManagers(), null);
        var uri = URI.create("wss://127.0.0.1:" + args[0] + "/client");
        var container = ContainerProvider.getWebSocketContainer();
        var builder = ClientEndpointConfig.Builder.create().preferredSubprotocols(List.of("probe"));
        var defaults = builder.build();
        var custom = builder.sslContext(context).build();
        var client = new WebSocketContextProbe();
        var session = container.connectToServer(client, custom, uri);
        if (!session.isSecure()) throw new AssertionError("insecure");
        session.close(new CloseReason(CloseReason.CloseCodes.NORMAL_CLOSURE, "bye"));
        System.out.println("trusted " + client.closed.join());
        try {
            container.connectToServer(new WebSocketContextProbe(), defaults, uri);
            throw new AssertionError("context leaked to a second connection");
        } catch (IOException | DeploymentException expected) {
            System.out.println("default rejected");
        }
    }
}
