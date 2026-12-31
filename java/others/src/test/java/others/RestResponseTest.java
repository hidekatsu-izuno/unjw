// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.servlet.http.HttpServletResponse;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import java.net.URI;
import java.util.Locale;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class RestResponseTest {
    // GlassFish 8 uses Jersey 4. Its builder retains state and accepts non-HTTP
    // status codes. Keep the stricter guest contract from RestResponseProbe.
    private static boolean isJersey(Response.ResponseBuilder builder) {
        return builder.getClass().getName().startsWith("org.glassfish.jersey.");
    }

    @Test
    void acceptedHasOptionalEntity() {
        try (Response empty = Response.accepted().build();
             Response withBody = Response.accepted("queued").build()) {
            assertEquals(HttpServletResponse.SC_ACCEPTED, empty.getStatus());
            assertFalse(empty.hasEntity());
            assertEquals(202, withBody.getStatus());
            assertEquals("queued", withBody.getEntity());
        }
    }

    @Test
    void builderReusePreservesTheFirstResponse() {
        Response.ResponseBuilder builder = Response.accepted("first")
                .language(Locale.ENGLISH).type(MediaType.TEXT_PLAIN_TYPE).header("Content-Length", 5);
        try (Response first = builder.build(); Response second = builder.build()) {
            assertEquals(Locale.ENGLISH, first.getLanguage());
            assertEquals(MediaType.TEXT_PLAIN_TYPE, first.getMediaType());
            assertEquals(5, first.getLength());
            if (isJersey(builder)) {
                assertEquals(202, second.getStatus());
                assertEquals("first", second.getEntity());
                assertEquals(MediaType.TEXT_PLAIN_TYPE, second.getMediaType());
                assertEquals(5, second.getLength());
            } else {
                assertEquals(200, second.getStatus());
                assertFalse(second.hasEntity());
                assertNull(second.getMediaType());
                assertEquals(-1, second.getLength());
            }
        }
    }

    @Test
    void temporaryRedirectKeepsEncodedLocation() {
        URI target = URI.create("https://example.org/a%20b?x=1");
        try (Response redirect = Response.temporaryRedirect(target).build()) {
            assertEquals(HttpServletResponse.SC_TEMPORARY_REDIRECT, redirect.getStatus());
            assertEquals(target, redirect.getLocation());
        }
    }

    @Test
    void statusRangeBoundaries() {
        for (int code : new int[] {100, 599}) {
            try (Response response = Response.status(code).build()) {
                assertEquals(code, response.getStatus());
            }
        }
        for (int code : new int[] {99, 600}) {
            if (isJersey(Response.ok())) {
                try (Response response = Response.status(code).build()) {
                    assertEquals(code, response.getStatus());
                }
            } else {
                assertThrows(IllegalArgumentException.class, () -> Response.status(code));
            }
        }
    }
}
