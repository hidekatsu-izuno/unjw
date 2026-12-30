package example;

import jakarta.ws.rs.*;
import jakarta.ws.rs.core.Application;
import java.util.Set;

@ApplicationPath("/api")
public class DynamicApi extends Application {
    private static int calls;

    @Override public Set<Class<?>> getClasses() {
        if (Boolean.getBoolean("checkOnce") && ++calls != 1) throw new AssertionError("registration repeated");
        if (Boolean.getBoolean("discover")) return Set.of();
        if (Boolean.getBoolean("unknown")) return Set.of(String.class);
        if (Boolean.getBoolean("conflict")) return Set.of(Visible.class, Hidden.class);
        return Boolean.getBoolean("hidden") ? Set.of(Hidden.class) : Set.of(Visible.class);
    }

    @Path("visible")
    public static class Visible {
        @GET public String read(@QueryParam("n") Integer n) { return String.valueOf(n); }
    }

    @Path("hidden")
    public static class Hidden {
        @GET public String read() { return "must not be published"; }
    }
}
