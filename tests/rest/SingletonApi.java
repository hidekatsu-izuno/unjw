package example;

import jakarta.ws.rs.*;
import jakarta.ws.rs.core.Application;
import java.util.Set;

@ApplicationPath("/api")
public class SingletonApi extends Application {
    private final Counter shared = new Counter(40);

    @Override public Set<Class<?>> getClasses() {
        return Boolean.getBoolean("fresh") ? Set.of(Flexible.class) : Set.of();
    }

    @Override public Set<Object> getSingletons() {
        if (Boolean.getBoolean("duplicate")) return Set.of(shared, new Counter(9));
        if (Boolean.getBoolean("fresh")) return Set.of(shared);
        return Set.of(shared, new Flexible());
    }

    @Path("counter")
    public static class Counter {
        private int value;
        Counter(int initial) { value = initial; }
        @GET public String tick() { return Integer.toString(++value); }
        @GET @Path("read") public String read() { return Integer.toString(value); }
    }

    @Path("flexible")
    public static class Flexible {
        private int value;
        @GET public String tick() { return Integer.toString(++value); }
    }

    @Path("absent")
    public static class Absent {
        @GET public String read() { return "not registered"; }
    }
}
