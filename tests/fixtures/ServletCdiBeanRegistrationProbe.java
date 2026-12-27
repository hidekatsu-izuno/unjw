package probe;

import jakarta.enterprise.context.ApplicationScoped;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.spi.AfterBeanDiscovery;
import jakarta.enterprise.inject.spi.BeanManager;
import jakarta.enterprise.inject.spi.CDI;
import jakarta.enterprise.inject.spi.Extension;
import jakarta.inject.Inject;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import java.io.IOException;

@Dependent
@WebServlet("/")
public class ServletCdiBeanRegistrationProbe extends HttpServlet {
    public interface Metadata { String next(); }

    @Dependent
    public static class Fallback implements Metadata {
        public String next() { return "fallback"; }
    }

    // No bean-defining annotation. Only the extension registers this class.
    public static class Group implements Metadata {
        private int count;
        public String next() { return Integer.toString(++count); }
    }

    public static class Second implements Metadata {
        private int count = 10;
        public String next() { return Integer.toString(++count); }
    }

    public static class Registered implements Extension {
        public void add(@Observes AfterBeanDiscovery event, BeanManager manager) {
            String mode = System.getProperty("probe.mode", "group");
            if (mode.equals("off")) return;
            Class<? extends Metadata> type = mode.equals("second") ? Second.class : Group.class;
            event.addBean().read(manager.createAnnotatedType(type))
                .beanClass(type).alternative(true).priority(2000).scope(ApplicationScoped.class);
        }
    }

    @Inject Metadata injected;

    public String result() {
        var selected = CDI.current().select(Metadata.class);
        if (!selected.isResolvable()) throw new AssertionError("metadata resolution");
        return "group " + injected.next() + " " + selected.get().next();
    }

    @Override protected void doGet(HttpServletRequest req, HttpServletResponse res) throws IOException {
        try {
            res.getWriter().println(result());
        } catch (Throwable failure) {
            failure.printStackTrace(res.getWriter());
        }
    }
}
