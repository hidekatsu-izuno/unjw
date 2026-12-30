package example;

import jakarta.ws.rs.*;
import jakarta.ws.rs.core.Application;
import jakarta.ws.rs.ext.*;
import java.lang.annotation.Annotation;
import java.lang.reflect.Type;
import java.util.Set;

@ApplicationPath("/api")
public class SelectedApi extends Application {
    @Override public Set<Class<?>> getClasses() {
        return Set.of(Visible.class, Selected.class, ClientOnly.class);
    }

    @Path("visible")
    public static class Visible {
        @GET public String read(@QueryParam("n") Integer number) {
            return String.valueOf(number);
        }
    }

    @Path("hidden")
    public static class Hidden {
        @GET public String read() { return "must not be published"; }
    }

    public static class PlusOne implements ParamConverter<Integer> {
        public Integer fromString(String value) { return Integer.valueOf(value) + 1; }
        public String toString(Integer value) { return value.toString(); }
    }

    // Explicit registration requires no @Provider annotation.
    public static class Selected implements ParamConverterProvider {
        @SuppressWarnings("unchecked")
        public <T> ParamConverter<T> getConverter(Class<T> raw, Type type, Annotation[] annotations) {
            return raw == Integer.class ? (ParamConverter<T>) new PlusOne() : null;
        }
    }

    @ConstrainedTo(RuntimeType.CLIENT)
    public static class ClientOnly implements jakarta.ws.rs.client.ClientRequestFilter {
        public void filter(jakarta.ws.rs.client.ClientRequestContext request) {
            throw new AssertionError("client filter invoked by server");
        }
    }

    @Provider
    public static class Ignored implements ParamConverterProvider {
        public Ignored() { throw new AssertionError("unregistered provider"); }
        public <T> ParamConverter<T> getConverter(Class<T> raw, Type type, Annotation[] annotations) {
            throw new AssertionError("unregistered provider");
        }
    }
}
