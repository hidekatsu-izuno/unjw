// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.ws.rs.ServiceUnavailableException;
import jakarta.ws.rs.client.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.ext.RuntimeDelegate;
import java.util.*;
import java.util.concurrent.Executors;
import javax.net.ssl.HttpsURLConnection;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class RestMessageBehaviorTest {
    @Test
    void retryDelayIsRelativeToTheSuppliedRequestTime() {
        var cause = new IllegalStateException("busy");
        var implicit = new ServiceUnavailableException(3L, cause);
        var explicit = new ServiceUnavailableException("later", 3L, cause);
        assertSame(cause, implicit.getCause());
        assertSame(cause, explicit.getCause());
        assertEquals("later", explicit.getMessage());
        for (var error : List.of(implicit, explicit, new ServiceUnavailableException("busy", 3L))) {
            assertEquals(503, error.getResponse().getStatus());
            assertEquals("3", error.getResponse().getHeaderString("Retry-After"));
            assertEquals(new Date(3500), error.getRetryTime(new Date(500)));
            assertEquals(Response.Status.SERVICE_UNAVAILABLE.toString(),
                    error.getResponse().getStatusInfo().getReasonPhrase());
        }
    }

    @Test
    void configurationAndLinkAreAppliedBeforeTransport() {
        var verifier = HttpsURLConnection.getDefaultHostnameVerifier();
        try (var scheduler = Executors.newSingleThreadScheduledExecutor();
             Client seed = ClientBuilder.newClient()) {
            seed.property("source", "seed");
            seed.register((ClientRequestFilter) request -> {
                assertEquals("GET", request.getMethod());
                assertEquals("/item/5", request.getUri().getPath());
                assertEquals("seed", request.getConfiguration().getProperty("source"));
                request.abortWith(Response.accepted().build());
            });
            try (Client client = ClientBuilder.newBuilder().withConfig(seed.getConfiguration())
                    .hostnameVerifier(verifier).scheduledExecutorService(scheduler).build()) {
                assertSame(verifier, client.getHostnameVerifier());
                var link = Link.fromUri("http://127.0.0.1:1/item/5").rel("self").build();
                try (var response = client.invocation(link).get()) {
                    assertEquals(202, response.getStatus());
                }
            }
            assertFalse(scheduler.isShutdown());
        }
    }

    @Test
    void multipartMetadataAndContentSurviveBuilding() throws Exception {
        var part = RuntimeDelegate.getInstance().createEntityPartBuilder("notes")
                .fileName("notes.txt").mediaType(MediaType.TEXT_PLAIN_TYPE)
                .content("hello", String.class).build();
        assertEquals("notes", part.getName());
        assertEquals("notes.txt", part.getFileName().orElseThrow());
        assertEquals(MediaType.TEXT_PLAIN_TYPE, part.getMediaType());
        assertEquals("hello", part.getContent(String.class));
    }

    @Test
    void serializedCacheDirectivesRoundTripThroughTheProvider() {
        var cache = new CacheControl();
        cache.setMaxAge(120);
        cache.setPrivate(true);
        cache.getPrivateFields().add("X-Secret");
        var copy = RuntimeDelegate.getInstance().createHeaderDelegate(CacheControl.class)
                .fromString(cache.toString());
        assertEquals(120, copy.getMaxAge());
        assertTrue(copy.isPrivate());
        assertEquals(List.of("X-Secret"), copy.getPrivateFields());
    }

    @Test
    void equalCookiesAndVariantsCanBeUsedAsLookupKeys() {
        var cookie = new NewCookie.Builder("id").value("7").path("/").build();
        var copy = new NewCookie.Builder("id").value("7").path("/").build();
        assertEquals(cookie.hashCode(), copy.hashCode());
        var variant = new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.JAPAN, "gzip");
        var key = new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.JAPAN, "gzip");
        assertEquals(variant.hashCode(), key.hashCode());
        assertEquals(variant, Map.of(cookie, variant).get(copy));
        assertEquals(cookie, Map.of(variant, cookie).get(key));
    }
}
