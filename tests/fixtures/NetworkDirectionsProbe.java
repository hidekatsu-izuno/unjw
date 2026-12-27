import java.io.IOException;
import java.net.*;
import java.nio.ByteBuffer;
import java.nio.channels.*;

public class NetworkDirectionsProbe {
    public static void main(String[] args) throws Exception {
        int port = Integer.parseInt(args[1]);
        InetAddress local = InetAddress.getByAddress(new byte[]{127,0,0,1});
        boolean outgoing = false;
        try (Socket client = new Socket()) {
            client.connect(new InetSocketAddress("127.0.0.1", Integer.parseInt(args[2])), 3000);
            outgoing = true;
        } catch (IOException denied) {}
        System.out.println("out " + outgoing);
        var bind = new InetSocketAddress(local, port);
        if (args[0].equals("classic")) {
            try (ServerSocket listener = new ServerSocket()) {
                try { listener.bind(bind); }
                catch (IOException denied) { System.out.println("denied"); return; }
                System.out.println("ready");
                try (Socket peer = listener.accept()) {
                    peer.getOutputStream().write(65);
                }
            }
        } else {
            try (var listener = args[0].equals("nio")
                    ? ServerSocketChannel.open() : ServerSocketChannel.open(StandardProtocolFamily.INET)) {
                try { listener.bind(bind); }
                catch (IOException denied) { System.out.println("denied"); return; }
                System.out.println("ready");
                try (var peer = listener.accept()) {
                    peer.write(ByteBuffer.wrap(new byte[]{65}));
                }
            }
        }
    }
}
