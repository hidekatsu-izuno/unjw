import example.Api;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.core.Application;
import jakarta.ws.rs.ext.Provider;
import java.net.URI;
import org.glassfish.jersey.jdkhttp.JdkHttpServerFactory;
import org.glassfish.jersey.server.ResourceConfig;

public class Reference {
    private static ResourceConfig configure(String[] args) throws ReflectiveOperationException {
        Class<?> resource = Class.forName(args[0]);
        if (Application.class.isAssignableFrom(resource)) {
            var application = resource.asSubclass(Application.class).getConstructor().newInstance();
            return ResourceConfig.forApplication(application);
        }
        ResourceConfig config = ResourceConfig.forApplication(new Api()).register(resource);
        var explicit = new java.util.HashMap<Class<?>, Class<?>>();
        for (int i = 1; i < args.length; i++) {
            Class<?> provider = Class.forName(args[i]);
            explicit.put(provider.getSuperclass(), provider);
        }
        for (Class<?> nested : resource.getDeclaredClasses()) {
            if (nested.isAnnotationPresent(Path.class) || nested.isAnnotationPresent(Provider.class)) {
                config.register(explicit.getOrDefault(nested, nested));
            }
        }
        return config;
    }

    public static void main(String[] args) throws ReflectiveOperationException {
        var config = configure(args);
        var server = JdkHttpServerFactory.createHttpServer(URI.create("http://127.0.0.1:0/"), config);
        System.out.println("Serving HTTP on http://127.0.0.1:" + server.getAddress().getPort() + "/");
    }
}
