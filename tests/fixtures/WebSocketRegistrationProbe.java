import jakarta.servlet.*;
import jakarta.servlet.annotation.WebListener;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.*;
import jakarta.websocket.*;
import jakarta.websocket.server.*;
import java.io.IOException;
import java.util.Set;

@WebServlet("/status")
public class WebSocketRegistrationProbe extends HttpServlet {
    private static final String KEY = "jakarta.websocket.server.ServerContainer";
    private static ServerContainer server;
    private static int rejected;

    @ServerEndpoint("/auto/{id}")
    public static class Automatic {
        @OnOpen public void open(Session s) {}
    }
    @ServerEndpoint("/explicit")
    public static class Explicit {
        @OnMessage public String echo(String text) { return text; }
    }
    @ServerEndpoint("/auto/{name}")
    public static class Conflict {
        @OnOpen public void open(Session s) {}
    }
    @ServerEndpoint("/bad")
    public static class Invalid {
        @OnOpen public void open(int value) {}
    }
    public static class Service extends Endpoint {
        public void onOpen(Session s, EndpointConfig config) {}
    }

    public static class Selection implements ServerApplicationConfig {
        public Set<Class<?>> getAnnotatedEndpointClasses(Set<Class<?>> candidates) {
            return Set.of(Automatic.class);
        }
        public Set<ServerEndpointConfig> getEndpointConfigs(Set<Class<? extends Endpoint>> candidates) {
            return Set.of();
        }
    }

    // Submit the same class before the application selector, and once more
    // in the listener after selection. Neither ordering may cause a conflict.
    public static class Initializer implements ServletContainerInitializer {
        public void onStartup(Set<Class<?>> types, ServletContext context) throws ServletException {
            server = (ServerContainer) context.getAttribute(KEY);
            try {
                server.addEndpoint(Automatic.class);
            } catch (DeploymentException unexpected) {
                throw new ServletException(unexpected);
            }
        }
    }

    @WebListener
    public static class Startup implements ServletContextListener {
        public void contextInitialized(ServletContextEvent event) {
            if (server == null || server != event.getServletContext().getAttribute(KEY)) {
                throw new IllegalStateException("missing initial server container");
            }
            server.setDefaultMaxTextMessageBufferSize(12345);
            try {
                server.addEndpoint(Automatic.class);
                server.addEndpoint(Explicit.class);
                server.addEndpoint(Explicit.class);
                server.addEndpoint(ServerEndpointConfig.Builder.create(Service.class, "/service").build());
                try { server.addEndpoint(Conflict.class); }
                catch (DeploymentException expected) { rejected++; }
                try { server.addEndpoint(Invalid.class); }
                catch (DeploymentException expected) { rejected++; }
                try { server.addEndpoint(String.class); }
                catch (DeploymentException expected) { rejected++; }
                try { server.addEndpoint(ServerEndpointConfig.Builder.create(Service.class, "/explicit").build()); }
                catch (DeploymentException expected) { rejected++; }
                try { server.addEndpoint(ServerEndpointConfig.Builder.create(Service.class, "/service").build()); }
                catch (DeploymentException expected) { rejected++; }
                server.addEndpoint(ServerEndpointConfig.Builder.create(Service.class, "/bad").build());
            } catch (DeploymentException unexpected) {
                throw new IllegalStateException(unexpected);
            }
        }
    }

    protected void doGet(HttpServletRequest req, HttpServletResponse res) throws IOException {
        Object attr = req.getServletContext().getAttribute(KEY);
        res.getWriter().print((attr == server) + "/" + rejected + "/" + server.getDefaultMaxTextMessageBufferSize());
    }
}
