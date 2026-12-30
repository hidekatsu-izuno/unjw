import jakarta.websocket.ContainerProvider;
import jakarta.websocket.WebSocketContainer;

public class WebSocketContainerProbe {
    static void show(WebSocketContainer c) {
        System.out.println(c.getDefaultAsyncSendTimeout() + "/" + c.getDefaultMaxSessionIdleTimeout()
                + "/" + c.getDefaultMaxTextMessageBufferSize() + "/" + c.getDefaultMaxBinaryMessageBufferSize());
    }

    public static void main(String[] args) {
        var a = ContainerProvider.getWebSocketContainer();
        var b = ContainerProvider.getWebSocketContainer();
        show(a);
        a.setAsyncSendTimeout(4294967299L);
        a.setDefaultMaxSessionIdleTimeout(8589934595L);
        a.setDefaultMaxTextMessageBufferSize(7001);
        a.setDefaultMaxBinaryMessageBufferSize(7002);
        show(a);
        show(b);
        a.setAsyncSendTimeout(-1);
        a.setDefaultMaxSessionIdleTimeout(0);
        show(a);
        if (a.getInstalledExtensions() == null) throw new AssertionError();
    }
}
