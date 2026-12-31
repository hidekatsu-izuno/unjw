// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.ws.rs.*;
import jakarta.ws.rs.container.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.ext.Provider;
import java.io.*;
import java.lang.annotation.*;
import java.net.URI;
import java.util.*;
import java.util.concurrent.TimeUnit;
import org.glassfish.jersey.internal.MapPropertiesDelegate;
import org.glassfish.jersey.server.*;
import org.junit.jupiter.api.*;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;

public class RestRouteBehaviorTest {
    @NameBinding @Retention(RetentionPolicy.RUNTIME)
    public @interface Tagged {}

    public static class Params {
        @QueryParam("q") @Encoded String raw;
        @QueryParam("q") String decoded;
    }

    @Path("items")
    public static class Items {
        private Response result(String value) {
            return Response.noContent().header("X-Result", value).build();
        }

        @Tagged @GET public Response read(@BeanParam Params p) { return result(p.raw + "|" + p.decoded); }
        @HEAD public Response metadata() { return result("metadata"); }
        @OPTIONS public Response options() { return result("options"); }
        @POST public Response insert() { return result("insert"); }
        @PUT public Response replace() { return result("replace"); }
        @DELETE public Response remove() { return result("remove"); }
        @PATCH public Response update() { return result("update"); }
    }

    @Provider @PreMatching
    public static class VerbOverride implements ContainerRequestFilter {
        public void filter(ContainerRequestContext request) throws IOException {
            ContainerRequestFilter rewrite = ctx -> ctx.setMethod("PATCH");
            if (request.containsHeaderString("X-Flags", ";", "edit"::equals)) rewrite.filter(request);
        }
    }

    @Provider @Tagged
    public static class Stamp implements ContainerResponseFilter {
        public void filter(ContainerRequestContext request, ContainerResponseContext response) throws IOException {
            ContainerResponseFilter tag = (in, out) -> out.getHeaders().putSingle("X-Tag", in.getMethod());
            tag.filter(request, response);
        }
    }

    private static boolean install(FeatureContext context) {
        Configurable<?> config = observed(FeatureContext.class, context);
        config.register(VerbOverride.class, new Class<?>[]{ContainerRequestFilter.class});
        config.register(Stamp.class, Map.of(ContainerResponseFilter.class, Priorities.HEADER_DECORATOR));
        return true;
    }

    @Test void dispatchUsesVerbBindingAndPreMatchingOverride() throws Exception {
        var raw = Params.class.getDeclaredField("raw");
        observed(Encoded.class, raw.getAnnotation(Encoded.class));
        assertFalse(Params.class.getDeclaredField("decoded").isAnnotationPresent(Encoded.class));
        var read = Items.class.getMethod("read", Params.class);
        observed(BeanParam.class, read.getParameters()[0].getAnnotation(BeanParam.class));
        var binding = read.getAnnotation(Tagged.class).annotationType();
        observed(NameBinding.class, binding.getAnnotation(NameBinding.class));
        assertTrue(Stamp.class.isAnnotationPresent(binding));
        observed(Provider.class, Stamp.class.getAnnotation(Provider.class));
        observed(PreMatching.class, VerbOverride.class.getAnnotation(PreMatching.class));
        Feature installFilters = RestRouteBehaviorTest::install;
        ResourceConfig config = new ResourceConfig(Items.class);
        config.register((Feature) ctx -> installFilters.configure(ctx));
        DynamicFeature trace = (info, ctx) -> {
            String name = info.getResourceMethod().getName();
            ctx.register((ContainerResponseFilter) (in, out) -> out.getHeaders().putSingle("X-Method", name));
        };
        config.register((DynamicFeature) (info, ctx) -> trace.configure(info, ctx));
        var server = new ApplicationHandler(config);
        try {
            for (var type : List.of(GET.class, POST.class, HEAD.class, PUT.class,
                    OPTIONS.class, DELETE.class, PATCH.class)) {
                var method = Arrays.stream(Items.class.getMethods())
                        .filter(m -> m.isAnnotationPresent(type)).findFirst().orElseThrow();
                var annotation = observed(type, method.getAnnotation(type));
                String verb = annotation.annotationType().getAnnotation(HttpMethod.class).value();
                var response = dispatch(server, verb, "keep;editor");
                assertEquals(method.getName(), response.getHeaderString("X-Method"), verb);
                assertEquals(verb.equals("GET") ? "GET" : null, response.getHeaderString("X-Tag"), verb);
                assertEquals(verb.equals("GET") ? "a%2Fb|a/b" : method.getName(), response.getHeaderString("X-Result"));
            }
            var changed = dispatch(server, "GET", "keep;edit");
            assertEquals("update", changed.getHeaderString("X-Result"));
            assertNull(changed.getHeaderString("X-Tag"));
        } finally {
            server.onShutdown(null);
        }
    }

    private ContainerResponse dispatch(ApplicationHandler server, String verb, String flags) throws Exception {
        var root = URI.create("http://localhost/");
        var request = new ContainerRequest(root, root.resolve("items?q=a%2Fb"), verb, null,
                new MapPropertiesDelegate(), server.getConfiguration());
        request.getHeaders().putSingle("X-Flags", flags);
        var response = server.apply(request, new ByteArrayOutputStream()).get(5, TimeUnit.SECONDS);
        assertEquals(204, response.getStatus(), verb);
        return response;
    }

    @Path("access")
    @jakarta.annotation.security.RolesAllowed("editor")
    public static class Access {
        @GET @Path("closed") @jakarta.annotation.security.DenyAll
        public Response closed() { throw new AssertionError("denied resource was invoked"); }

        @GET @Path("open") @jakarta.annotation.security.PermitAll
        public Response open(@QueryParam("id") @DefaultValue("invalid") RestBuilderPolicyTest.Key id) {
            return Response.noContent().header("X-Key", id.value()).build();
        }
    }

    private static ContainerResponse request(ApplicationHandler server, String relative) throws Exception {
        var base = URI.create("http://localhost/");
        var request = new ContainerRequest(base, base.resolve(relative), "GET", null,
                new MapPropertiesDelegate(), server.getConfiguration());
        return server.apply(request, new ByteArrayOutputStream()).get(5, TimeUnit.SECONDS);
    }

    @Test void methodOverridesAndLazyConversionAreAppliedAtDispatch() throws Exception {
        var deny = jakarta.annotation.security.DenyAll.class;
        var permit = jakarta.annotation.security.PermitAll.class;
        var lazy = jakarta.ws.rs.ext.ParamConverter.Lazy.class;
        observed(deny, Access.class.getMethod("closed").getAnnotation(deny));
        observed(permit, Access.class.getMethod("open", RestBuilderPolicyTest.Key.class).getAnnotation(permit));
        observed(lazy, RestBuilderPolicyTest.Keys.class.getAnnotation(lazy));
        var config = new ResourceConfig(Access.class);
        // Exclude GlassFish's automatic JWT filter, which needs a full CDI web application.
        config.property(ServerProperties.FEATURE_AUTO_DISCOVERY_DISABLE, true);
        config.property(ServerProperties.METAINF_SERVICES_LOOKUP_DISABLE, true);
        config.register(org.glassfish.jersey.server.filter.RolesAllowedDynamicFeature.class);
        config.register(new RestBuilderPolicyTest.Converters());
        var server = new ApplicationHandler(config);
        try {
            assertEquals(403, request(server, "access/closed").getStatus());
            var valid = request(server, "access/open?id=ff");
            assertEquals(204, valid.getStatus());
            assertEquals("255", valid.getHeaderString("X-Key"));
            var invalid = assertThrows(java.util.concurrent.ExecutionException.class,
                    () -> request(server, "access/open"));
            assertInstanceOf(NumberFormatException.class, invalid.getCause());
        } finally { server.onShutdown(null); }
    }
}
