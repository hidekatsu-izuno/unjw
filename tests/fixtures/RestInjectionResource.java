import jakarta.ws.rs.*;
import java.util.List;

@Path("injection")
public class RestInjectionResource {
    private final RestParameterResource.Label id;
    public RestInjectionResource() { throw new AssertionError("expected the injectable constructor"); }
    @Encoded
    public RestInjectionResource(@PathParam("id") RestParameterResource.Label id) {
        this.id = id;
    }

    public static class Parent {
        @QueryParam("n") public List<Integer> numbers;
    }
    public static class Params extends Parent {
        private final RestParameterResource.Label tag;
        private RestParameterResource.Label header;

        public Params(@QueryParam("tag") @DefaultValue("other") RestParameterResource.Label tag) {
            this.tag = tag;
        }

        @HeaderParam("X-Input")
        public void setHeader(RestParameterResource.Label value) { header = value; }
    }

    @BeanParam public Params params;
    @CookieParam("tag") public RestParameterResource.Label cookie;

    @GET @Path("{id}")
    public String read() {
        return id.value() + ":" + params.tag.value() + ":" + params.header.value()
            + ":" + params.numbers + ":" + cookie.value();
    }
    @GET @Path("scope/{id}") @Encoded
    public String scope(@QueryParam("tag") String tag) {
        return id.value() + ":" + params.tag.value() + ":" + tag;
    }

    @GET @Path("bean/{id}")
    public String bean(@Encoded @BeanParam Params second) {
        return params.tag.value() + ":" + second.tag.value();
    }

    @GET @Path("copy/{id}")
    public String copy() { return read(); }
    @GET @Path("nested/{id}")
    public String nested(@BeanParam Params second) {
        return read() + ":" + second.tag.value();
    }
}
