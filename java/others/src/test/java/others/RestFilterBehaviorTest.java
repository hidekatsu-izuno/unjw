// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.ws.rs.client.*;
import jakarta.ws.rs.core.*;
import java.lang.annotation.Annotation;
import java.net.URI;
import java.util.*;
import java.util.concurrent.atomic.AtomicBoolean;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class RestFilterBehaviorTest {
    private static final URI LOCAL = URI.create("http://127.0.0.1:1/items");
    private static final String EPOCH = "Thu, 01 Jan 1970 00:00:00 GMT";

    @Test
    void requestHeadersAndEntityChangesReachTheNextFilter() {
        AtomicBoolean checked = new AtomicBoolean();
        try (Client client = ClientBuilder.newClient()) {
            client.register((ClientRequestFilter) request -> {
                request.setProperty("temporary", "value");
                assertTrue(request.getPropertyNames().contains("temporary"));
                request.removeProperty("temporary");
                assertNull(request.getProperty("temporary"));
                assertTrue(request.containsHeaderString("X-Items", "two"::equals));
                assertTrue(request.containsHeaderString("X-Parts", ";", "b"::equals));
                assertEquals("one,two", request.getStringHeaders().getFirst("X-Items"));
                assertEquals(new Date(0), request.getDate());
                assertEquals(MediaType.TEXT_PLAIN_TYPE, request.getMediaType());
                assertEquals(Locale.JAPANESE, request.getLanguage());
                request.setMethod("PATCH");
                request.setEntity("changed");
                assertEquals("changed", request.getEntity());
                request.setEntity("{}", new Annotation[0], MediaType.APPLICATION_JSON_TYPE);
                assertEquals(0, request.getEntityAnnotations().length);
            }, 100);
            client.register((ClientRequestFilter) request -> {
                assertEquals("PATCH", request.getMethod());
                assertEquals("{}", request.getEntity());
                assertEquals(MediaType.APPLICATION_JSON_TYPE, request.getMediaType());
                assertTrue(request.getAcceptableMediaTypes().contains(MediaType.APPLICATION_JSON_TYPE));
                checked.set(true);
                request.abortWith(Response.noContent().build());
            }, 200);
            var headers = new MultivaluedHashMap<String, Object>();
            headers.putSingle("X-Items", "one,two");
            headers.putSingle("X-Parts", "a;b");
            headers.putSingle("Date", EPOCH);
            Variant variant = new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.JAPANESE, null);
            try (Response response = client.target(LOCAL).request(MediaType.TEXT_PLAIN_TYPE)
                    .headers(headers).accept(MediaType.APPLICATION_JSON_TYPE).accept("text/plain")
                    .acceptLanguage(Locale.JAPANESE).acceptLanguage("en").acceptEncoding("gzip")
                    .cookie("first", "a").cookie(new Cookie.Builder("second").value("b").build())
                    .cacheControl(new CacheControl()).post(Entity.entity("body", variant))) {
                assertEquals(204, response.getStatus());
                assertTrue(checked.get());
            }
        }
    }

    @Test
    void responseFilterReadsTypedFieldsAndChangesFinalStatus() {
        try (Client client = ClientBuilder.newClient()) {
            client.register((ClientRequestFilter) request -> request.abortWith(
                    Response.ok().type("text/plain").language("ja").location(LOCAL)
                            .header("X-Items", "one,two").header("X-Parts", "a;b")
                            .header("Date", EPOCH).header("Content-Length", "0")
                            .cookie(new NewCookie.Builder("session").value("42").build())
                            .allow("GET", "HEAD").tag("version").link(LOCAL, "self")
                            .lastModified(new Date(1000)).build()));
            client.register((ClientResponseFilter) (request, response) -> {
                assertEquals(200, response.getStatusInfo().getStatusCode());
                assertTrue(response.containsHeaderString("X-Items", "one"::equals));
                assertTrue(response.containsHeaderString("X-Parts", ";", "a"::equals));
                assertEquals(Set.of("GET", "HEAD"), response.getAllowedMethods());
                assertEquals("42", response.getCookies().get("session").getValue());
                assertEquals(new Date(0), response.getDate());
                assertEquals(new Date(1000), response.getLastModified());
                assertEquals(new EntityTag("version"), response.getEntityTag());
                assertEquals(Locale.JAPANESE, response.getLanguage());
                assertEquals(0, response.getLength());
                assertFalse(response.hasEntity());
                assertEquals(LOCAL, response.getLocation());
                assertEquals(MediaType.TEXT_PLAIN_TYPE, response.getMediaType());
                assertEquals(1, response.getLinks().size());
                assertTrue(response.hasLink("self"));
                assertEquals(LOCAL, response.getLink("self").getUri());
                assertEquals(LOCAL, response.getLinkBuilder("self").build().getUri());
                response.setStatusInfo(Response.Status.ACCEPTED);
            });
            try (Response result = client.target(LOCAL).request().get()) {
                assertEquals(202, result.getStatus());
            }
        }
    }

    @Test
    void processingFailuresKeepTheResponseAndCause() {
        try (Response response = Response.serverError().build()) {
            var error = new ResponseProcessingException(response, "failed");
            assertSame(response, error.getResponse());
            assertEquals("failed", error.getMessage());
            var cause = new IllegalArgumentException("invalid data");
            assertSame(cause, new ResponseProcessingException(response, cause).getCause());
        }
        Entity<String> payload = Entity.text("data");
        assertEquals(payload.hashCode(), Entity.text("data").hashCode());
        assertTrue(payload.toString().contains("data"));
    }
}
