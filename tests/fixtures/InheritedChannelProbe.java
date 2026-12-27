import java.net.InetSocketAddress;
import java.nio.ByteBuffer;
import java.nio.channels.Channel;
import java.nio.channels.SelectionKey;
import java.nio.channels.Selector;
import java.nio.channels.ServerSocketChannel;
import java.nio.channels.SocketChannel;

public final class InheritedChannelProbe extends ClassLoader {
    public static final class Reader {
        public static Channel channel() throws Exception {
            return java.nio.channels.spi.SelectorProvider.provider().inheritedChannel();
        }
    }

    private java.lang.reflect.Method reader() throws Exception {
        try (java.io.InputStream in = getResourceAsStream("Reader.bin")) {
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            byte[] buffer = new byte[1024];
            for (int count; (count = in.read(buffer)) >= 0;) out.write(buffer, 0, count);
            byte[] bytes = out.toByteArray();
            return defineClass("InheritedChannelProbe$Reader", bytes, 0, bytes.length)
                    .getMethod("channel");
        }
    }

    private static void require(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    private static void exchange(SocketChannel socket) throws Exception {
        System.out.println("connected|" + socket.isConnected() + "|"
                + ((InetSocketAddress) socket.getLocalAddress()).getAddress().isLoopbackAddress()
                + "|" + ((InetSocketAddress) socket.getRemoteAddress()).getAddress().isLoopbackAddress());
        ByteBuffer byteValue = ByteBuffer.allocate(1);
        require(socket.read(byteValue) == 1, "Inherited socket did not read the peer byte");
        byteValue.flip();
        byteValue.put(0, (byte) (byteValue.get(0) + 1));
        require(socket.write(byteValue) == 1, "Inherited socket did not echo the byte");
        System.out.println("exchange|" + byteValue.get(0));
    }

    public static void main(String[] args) throws Exception {
        java.lang.reflect.Method reader = args.length > 1 ? new InheritedChannelProbe().reader() : null;
        Channel inherited = reader != null && args[1].equals("first")
                ? (Channel)reader.invoke(null) : System.inheritedChannel();
        if (reader != null) {
            require(inherited == reader.invoke(null), "Different channel in dynamically defined class");
        }
        require(inherited == System.inheritedChannel(), "Inherited channel identity changed");
        if (args.length == 0) {
            System.out.println("ordinary|" + (inherited == null));
            return;
        }
        System.out.println("identity|" + (inherited != null) + "|" + inherited.isOpen());
        if (args[0].equals("listener")) {
            ServerSocketChannel server = (ServerSocketChannel) inherited;
            server.configureBlocking(false);
            try (Selector selector = Selector.open()) {
                SelectionKey key = server.register(selector, SelectionKey.OP_ACCEPT);
                System.out.println("listener|" + (((InetSocketAddress) server.getLocalAddress()).getPort() > 0)
                        + "|" + (selector.select(3000) == 1) + "|" + key.isAcceptable());
                try (SocketChannel accepted = server.accept()) {
                    exchange(accepted);
                }
            }
        } else {
            exchange((SocketChannel) inherited);
        }
        System.out.flush();
        inherited.close();
        require(!inherited.isOpen(), "Closed inherited channel remained open");
        require(inherited == System.inheritedChannel(), "Closed inherited channel was replaced");
        if (reader != null && inherited != reader.invoke(null)) System.exit(3);
        System.out.println("detached stdout");
        System.err.println("detached stderr");
    }
}
