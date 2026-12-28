import jakarta.ws.rs.SeBootstrap;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.ext.RuntimeDelegate;
import java.util.concurrent.CompletionStage;

public class RestDelegateProbe {
    public static final class App extends Application {}
    public static final class Delegate extends RuntimeDelegate {
        public UriBuilder createUriBuilder() { System.out.println("uri"); return null; }
        public Response.ResponseBuilder createResponseBuilder() { throw new AssertionError(); }
        public Variant.VariantListBuilder createVariantListBuilder() { throw new AssertionError(); }
        public Link.Builder createLinkBuilder() { throw new AssertionError(); }
        public <T> T createEndpoint(Application app, Class<T> type) { throw new AssertionError(); }
        public <T> HeaderDelegate<T> createHeaderDelegate(Class<T> type) { throw new AssertionError(); }
        public SeBootstrap.Configuration.Builder createConfigurationBuilder() {
            System.out.println("configuration");
            return null;
        }
        public EntityPart.Builder createEntityPartBuilder(String name) {
            System.out.println("part " + name);
            return null;
        }
        public CompletionStage<SeBootstrap.Instance> bootstrap(Application app, SeBootstrap.Configuration config) {
            System.out.println(app.getClasses().isEmpty() + ":" + app.getProperties().isEmpty());
            return null;
        }
        public CompletionStage<SeBootstrap.Instance> bootstrap(Class<? extends Application> app, SeBootstrap.Configuration config) {
            System.out.println(app == App.class);
            return null;
        }
    }

    public static void main(String[] args) {
        if (args.length > 0) {
            String key = RuntimeDelegate.class.getName();
            if (args.length > 1) System.setProperty("java.home", args[1]);
            System.setProperty(key, args[0].equals("service") || args[0].equals("file")
                ? "invalid.Missing" : Delegate.class.getName());
            System.out.println(UriBuilder.newInstance() == null);
            RuntimeDelegate found = RuntimeDelegate.getInstance();
            System.out.println(found instanceof Delegate);
            System.clearProperty(key);
            System.out.println(found == RuntimeDelegate.getInstance());
            RuntimeDelegate.setInstance(new Delegate());
            System.out.println(found != RuntimeDelegate.getInstance());
            RuntimeDelegate.setInstance(null);
            if (args[0].equals("service")) {
                System.out.println(RuntimeDelegate.getInstance() instanceof Delegate);
            }
            return;
        }
        RuntimeDelegate delegate = new Delegate();
        RuntimeDelegate.setInstance(delegate);
        try {
            System.out.println(RuntimeDelegate.getInstance() == delegate);
            System.out.println(Link.Builder.class.isInterface());
            System.out.println(Response.StatusType.class.isInterface());
            RuntimeDelegate.HeaderDelegate<String> formatter = new RuntimeDelegate.HeaderDelegate<>() {
                public String fromString(String text) { return text.trim(); }
                public String toString(String value) { return "<" + value + ">"; }
            };
            System.out.println(formatter.toString(formatter.fromString("  test  ")));
            System.out.println(new Application().getSingletons().isEmpty());
            SeBootstrap.Configuration.builder();
            EntityPart.withName("demo");
            SeBootstrap.start(new App(), null);
            SeBootstrap.start(App.class, null);
        } finally {
            RuntimeDelegate.setInstance(null);
        }
    }
}
