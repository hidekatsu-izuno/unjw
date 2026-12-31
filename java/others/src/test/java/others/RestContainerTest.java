// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.ws.rs.Path;
import jakarta.ws.rs.container.*;
import jakarta.ws.rs.core.*;
import java.net.URI;
import java.util.*;
import org.glassfish.jersey.internal.MapPropertiesDelegate;
import org.glassfish.jersey.server.ContainerRequest;
import org.glassfish.jersey.server.ContainerResponse;
import org.glassfish.jersey.server.ResourceConfig;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class RestContainerTest {
    private final URI base = URI.create("https://example.org/app/");
    private final URI location = base.resolve("items/1?q=2");
    private final ContainerRequest request = new ContainerRequest(base, location, "GET",
            null, new MapPropertiesDelegate(), new ResourceConfig());

    @Test
    void requestHeadersDecodeTypesAndSortQualityWeights() {
        request.header("Content-Type", "text/plain");
        request.header("Content-Length", "42");
        request.header("Content-Language", "ja");
        request.header("Accept", "text/plain;q=0.1, application/json");
        request.header("Accept-Language", "ja, en;q=0.2");
        request.header("Date", "Thu, 01 Jan 1970 00:00:00 GMT");
        HttpHeaders headers = request;
        assertEquals(Locale.JAPANESE, headers.getAcceptableLanguages().getFirst());
        assertEquals(MediaType.APPLICATION_JSON_TYPE, headers.getAcceptableMediaTypes().getFirst());
        assertEquals(Locale.JAPANESE, headers.getLanguage());
        assertEquals(42, headers.getLength());
        assertEquals(MediaType.TEXT_PLAIN_TYPE, headers.getMediaType());
        assertEquals(new Date(0), headers.getDate());
        ContainerRequestContext filter = request;
        assertEquals(Locale.JAPANESE, filter.getLanguage());
        assertEquals(42, filter.getLength());
        assertEquals(MediaType.TEXT_PLAIN_TYPE, filter.getMediaType());
        assertEquals(new Date(0), filter.getDate());
    }

    @Test
    void requestPropertiesAndMutableUriBuildersAreIndependent() {
        ContainerRequestContext filter = request;
        filter.setProperty("key", "item");
        assertTrue(filter.hasProperty("key"));
        assertTrue(filter.getPropertyNames().contains("key"));
        filter.removeProperty("key");
        assertFalse(filter.hasProperty("key"));
        UriInfo info = filter.getUriInfo();
        assertEquals(base.resolve("items/1"), info.getAbsolutePath());
        assertEquals(base.resolve("items/1/name"), info.getAbsolutePathBuilder().path("name").build());
        assertEquals(base, info.getBaseUriBuilder().build());
        assertEquals(location, info.getRequestUriBuilder().build());
    }

    @Test
    void matchingConditionalGetReturnsNotModified() {
        request.header("If-None-Match", "\"v1\"");
        Request conditional = request;
        assertNull(conditional.evaluatePreconditions(new EntityTag("v2")));
        try (Response response = conditional.evaluatePreconditions(new EntityTag("v1")).build()) {
            assertEquals(304, response.getStatus());
            assertEquals("\"v1\"", response.getEntityTag().toString());
        }
    }

    @Test
    void responseContextExposesMetadataAndAllowsReplacement() {
        NewCookie cookie = new NewCookie.Builder("session").value("abc").build();
        try (Response response = Response.ok("hello").type("text/plain").language("ja")
                .header("Content-Length", 5).header("Date", new Date(0))
                .lastModified(new Date(1000)).allow("GET", "HEAD").tag("version")
                .location(location).link(base, "parent").cookie(cookie).build()) {
            ContainerResponseContext view = new ContainerResponse(request, response);
            assertEquals(200, view.getStatusInfo().getStatusCode());
            assertEquals(Set.of("GET", "HEAD"), view.getAllowedMethods());
            NewCookie parsed = view.getCookies().get("session");
            assertEquals(cookie.getName(), parsed.getName());
            assertEquals(cookie.getValue(), parsed.getValue());
            assertEquals(cookie.getVersion(), parsed.getVersion());
            assertEquals(new Date(0), view.getDate());
            assertEquals(new Date(1000), view.getLastModified());
            assertEquals(new EntityTag("version"), view.getEntityTag());
            assertEquals(String.class, view.getEntityType());
            assertEquals(Locale.JAPANESE, view.getLanguage());
            assertEquals(5, view.getLength());
            assertEquals(location, view.getLocation());
            assertEquals(MediaType.TEXT_PLAIN_TYPE, view.getMediaType());
            assertTrue(view.hasLink("parent"));
            assertEquals(1, view.getLinks().size());
            assertEquals(base, view.getLink("parent").getUri());
            assertEquals(base, view.getLinkBuilder("parent").build().getUri());
            assertEquals("5", view.getStringHeaders().getFirst("Content-Length"));
            view.setEntity(42);
            view.setStatusInfo(Response.Status.ACCEPTED);
            assertEquals(Integer.class, view.getEntityType());
            assertEquals(202, view.getStatus());
        }
    }

    @Test
    void responseBuilderReplacesAllHeaders() {
        var map = new MultivaluedHashMap<String, Object>(2);
        map.add("X-New", "x");
        try (Response response = Response.ok().header("X-Old", "y").replaceAll(map).build()) {
            assertFalse(response.getMetadata().containsKey("X-Old"));
            assertEquals("x", response.getMetadata().getFirst("X-New"));
        }
    }

    @Test
    void multivaluedMapDistinguishesEqualityFromValueOrder() {
        AbstractMultivaluedMap<String, String> values = new MultivaluedHashMap<>();
        values.putSingle("k", "a");
        values.addAll("k", List.of("b", "c"));
        assertEquals("a", values.getFirst("k"));
        assertEquals(1, values.size());
        assertTrue(values.containsKey("k"));
        assertTrue(values.containsValue(List.of("a", "b", "c")));
        assertEquals(Set.of("k"), values.keySet());
        assertEquals(1, values.entrySet().size());
        assertEquals(1, values.values().size());
        var copy = new MultivaluedHashMap<String, String>();
        copy.put("k", List.of("c", "b", "a"));
        assertFalse(values.equals(copy));
        assertTrue(values.equalsIgnoreValueOrder(copy));
        assertEquals(List.of("a", "b", "c"), values.put("k", copy.get("k")));
        assertEquals(copy.hashCode(), values.hashCode());
        assertEquals(copy.toString(), values.toString());
        assertEquals(copy.get("k"), values.remove("k"));
        assertTrue(values.isEmpty());
        values.putAll(copy);
        assertEquals(copy, values);
        values.clear();
        assertTrue(values.isEmpty());
    }

    @Path("items")
    public static class Items {
        @Path("{id}")
        public void item() {}
    }

    @Test
    void resourceAndMethodPathsExpandVariables() throws Exception {
        assertEquals("items", Link.fromResource(Items.class).build().getUri().getPath());
        assertEquals("42", Link.fromMethod(Items.class, "item").build(42).getUri().getPath());
        assertEquals(base.resolve("42"), UriBuilder.fromUri(base).path(Items.class.getMethod("item")).build(42));
    }

    @Test
    void genericEntityPreservesTheElementType() {
        class Names extends GenericEntity<List<String>> {
            Names(List<String> names) { super(names); }
        }
        class NameType extends GenericType<List<String>> {
            NameType() { super(); }
        }
        GenericEntity<List<String>> entity = new Names(List.of("sample"));
        GenericType<List<String>> type = new NameType();
        assertEquals(type.getType(), entity.getType());
        assertTrue(type.toString().contains("java.lang.String"));
        assertTrue(entity.toString().contains("sample"));
        MediaType any = new MediaType();
        assertTrue(any.isWildcardType());
        assertTrue(any.isWildcardSubtype());
        assertEquals(MediaType.WILDCARD_TYPE.hashCode(), any.hashCode());
        assertEquals("UTF-8", new MediaType("text", "plain", "UTF-8").getParameters().get("charset"));
        assertEquals("v", new Form().param("k", "v").asMap().getFirst("k"));
    }
}
