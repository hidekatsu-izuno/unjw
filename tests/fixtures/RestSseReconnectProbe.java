import jakarta.ws.rs.client.*;
import jakarta.ws.rs.sse.*;
import java.util.concurrent.*;

public class RestSseReconnectProbe {
    public static void main(String[] args) throws Exception {
        CountDownLatch done = new CountDownLatch(1);
        StringBuilder received = new StringBuilder();
        try (Client client = ClientBuilder.newClient();
             SseEventSource source = SseEventSource.target(client.target(args[0])).build()) {
            source.register(event -> {
                received.append(event.readData());
                System.out.println("received "+event.readData());
                System.out.flush();
            }, error -> { error.printStackTrace(); done.countDown(); }, done::countDown);
            source.open();
            if (!done.await(15, TimeUnit.SECONDS) || !"firstsecond".equals(received.toString()))
                throw new AssertionError(received.toString());
        }
    }
}
