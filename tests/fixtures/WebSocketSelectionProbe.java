import java.io.IOException;
import java.util.Set;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.*;
import jakarta.websocket.*;
import jakarta.websocket.server.*;

@WebServlet("/status")
public class WebSocketSelectionProbe extends HttpServlet {
    private static int instances, annotations, programs;

    @ServerEndpoint("/room/{id}")
    public static class Room {
        @OnOpen public void open(Session s) {}
    }

    @ServerEndpoint("/room/{name}")
    public static class Other {
        @OnOpen public void open(Session s) {}
    }

    public static class Service extends Endpoint {
        public void onOpen(Session session, EndpointConfig config) {}
    }

    public static class Application implements ServerApplicationConfig {
        public Application() { instances++; }
        public Set<Class<?>> getAnnotatedEndpointClasses(Set<Class<?>> candidates) {
            if (candidates.size() != 1 || !candidates.contains(Room.class)) {
                throw new IllegalStateException("WAR annotations");
            }
            annotations++;
            return candidates;
        }
        public Set<ServerEndpointConfig> getEndpointConfigs(Set<Class<? extends Endpoint>> candidates) {
            if (candidates.size() != 1 || !candidates.contains(Service.class)) {
                throw new IllegalStateException("WAR programmatic endpoints");
            }
            programs++;
            return Set.of(ServerEndpointConfig.Builder.create(Service.class,
                System.getProperty("service.path", "/service")).build());
        }
    }
    public static class Again extends Application {
        public Set<ServerEndpointConfig> getEndpointConfigs(Set<Class<? extends Endpoint>> candidates) {
            programs++;
            if (!candidates.remove(Service.class)) {
                throw new IllegalStateException("missing service candidate");
            }
            return Set.of();
        }
    }
    public static class Library implements ServerApplicationConfig {
        public Library() { instances++; }
        public Set<Class<?>> getAnnotatedEndpointClasses(Set<Class<?>> candidates) {
            if (candidates.size() != 1 || !candidates.contains(Other.class)) {
                throw new IllegalStateException("JAR annotations");
            }
            annotations++;
            return Boolean.getBoolean("select.other") ? candidates : Set.of();
        }
        public Set<ServerEndpointConfig> getEndpointConfigs(Set<Class<? extends Endpoint>> candidates) {
            if (!candidates.isEmpty()) throw new IllegalStateException("JAR programmatic endpoints");
            programs++;
            return Set.of();
        }
    }

    protected void doGet(HttpServletRequest req, HttpServletResponse res) throws IOException {
        res.getWriter().print(instances + "/" + annotations + "/" + programs);
    }
}
