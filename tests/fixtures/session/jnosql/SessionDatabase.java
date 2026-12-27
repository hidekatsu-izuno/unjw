package probe;

import jakarta.annotation.Priority;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.enterprise.inject.Alternative;
import jakarta.enterprise.inject.Produces;
import java.util.Map;
import org.eclipse.jnosql.communication.Settings;
import org.eclipse.jnosql.communication.keyvalue.BucketManager;
import org.eclipse.jnosql.databases.redis.communication.RedisConfiguration;
import org.eclipse.jnosql.databases.redis.communication.RedisConfigurations;

// Test application only. The stock supplier expects a MicroProfile Config provider.
@ApplicationScoped
public class SessionDatabase {
    @Produces
    @ApplicationScoped
    @Alternative
    @Priority(2000)
    public BucketManager bucket() {
        int port = Integer.parseInt(System.getProperty("probe.redis.port"));
        Settings settings = Settings.of(Map.of(
            RedisConfigurations.HOST.get(), "127.0.0.1",
            RedisConfigurations.PORT.get(), Integer.toString(port)));
        return new RedisConfiguration().apply(settings).apply("0");
    }
}
