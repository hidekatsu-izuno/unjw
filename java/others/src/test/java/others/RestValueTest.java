// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;
import jakarta.ws.rs.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.client.Entity;
import java.net.URI;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class RestValueTest {

    @Test
    void checkBadRequestException() throws Exception {
        assertEquals(400, new jakarta.ws.rs.BadRequestException(Response.status(400).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.BadRequestException(Response.status(400).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(400, new jakarta.ws.rs.BadRequestException("sample").getResponse().getStatus());
        assertEquals(400, new jakarta.ws.rs.BadRequestException("sample", Response.status(400).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(400, new jakarta.ws.rs.BadRequestException("sample", Response.status(400).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.BadRequestException("sample", Response.status(400).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(400, new jakarta.ws.rs.BadRequestException("sample", new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.BadRequestException("sample", new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(400, new jakarta.ws.rs.BadRequestException(new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.BadRequestException(new IllegalArgumentException("cause")).getCause().getMessage());
    }

    @Test
    void checkClientErrorException() throws Exception {
        assertEquals(400, new jakarta.ws.rs.ClientErrorException(400, new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ClientErrorException(400, new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(400, new jakarta.ws.rs.ClientErrorException(Response.Status.fromStatusCode(400), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ClientErrorException(Response.Status.fromStatusCode(400), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(400, new jakarta.ws.rs.ClientErrorException(Response.status(400).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(400, new jakarta.ws.rs.ClientErrorException(Response.status(400).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ClientErrorException(Response.status(400).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(400, new jakarta.ws.rs.ClientErrorException("sample", 400).getResponse().getStatus());
        assertEquals(400, new jakarta.ws.rs.ClientErrorException("sample", 400, new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ClientErrorException("sample", 400, new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(400, new jakarta.ws.rs.ClientErrorException("sample", Response.Status.fromStatusCode(400)).getResponse().getStatus());
        assertEquals(400, new jakarta.ws.rs.ClientErrorException("sample", Response.Status.fromStatusCode(400), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ClientErrorException("sample", Response.Status.fromStatusCode(400), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(400, new jakarta.ws.rs.ClientErrorException("sample", Response.status(400).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(400, new jakarta.ws.rs.ClientErrorException("sample", Response.status(400).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ClientErrorException("sample", Response.status(400).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
    }

    @Test
    void checkForbiddenException() throws Exception {
        assertEquals(403, new jakarta.ws.rs.ForbiddenException(Response.status(403).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(403, new jakarta.ws.rs.ForbiddenException(Response.status(403).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ForbiddenException(Response.status(403).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(403, new jakarta.ws.rs.ForbiddenException("sample").getResponse().getStatus());
        assertEquals(403, new jakarta.ws.rs.ForbiddenException("sample", Response.status(403).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(403, new jakarta.ws.rs.ForbiddenException("sample", Response.status(403).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ForbiddenException("sample", Response.status(403).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(403, new jakarta.ws.rs.ForbiddenException("sample", new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ForbiddenException("sample", new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(403, new jakarta.ws.rs.ForbiddenException(new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ForbiddenException(new IllegalArgumentException("cause")).getCause().getMessage());
    }

    @Test
    void checkInternalServerErrorException() throws Exception {
        assertEquals(500, new jakarta.ws.rs.InternalServerErrorException().getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.InternalServerErrorException(Response.status(500).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.InternalServerErrorException(Response.status(500).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.InternalServerErrorException(Response.status(500).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.InternalServerErrorException("sample").getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.InternalServerErrorException("sample", Response.status(500).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.InternalServerErrorException("sample", Response.status(500).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.InternalServerErrorException("sample", Response.status(500).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.InternalServerErrorException("sample", new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.InternalServerErrorException("sample", new IllegalArgumentException("cause")).getCause().getMessage());
    }

    @Test
    void checkNotAcceptableException() throws Exception {
        assertEquals(406, new jakarta.ws.rs.NotAcceptableException(Response.status(406).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(406, new jakarta.ws.rs.NotAcceptableException(Response.status(406).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotAcceptableException(Response.status(406).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(406, new jakarta.ws.rs.NotAcceptableException("sample").getResponse().getStatus());
        assertEquals(406, new jakarta.ws.rs.NotAcceptableException("sample", Response.status(406).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(406, new jakarta.ws.rs.NotAcceptableException("sample", Response.status(406).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotAcceptableException("sample", Response.status(406).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(406, new jakarta.ws.rs.NotAcceptableException("sample", new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotAcceptableException("sample", new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(406, new jakarta.ws.rs.NotAcceptableException(new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotAcceptableException(new IllegalArgumentException("cause")).getCause().getMessage());
    }

    @Test
    void checkNotAllowedException() throws Exception {
        assertEquals(405, new jakarta.ws.rs.NotAllowedException(Response.status(405).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertThrows(java.lang.IllegalArgumentException.class, () -> new jakarta.ws.rs.NotAllowedException(Response.status(405).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertThrows(java.lang.IllegalArgumentException.class, () -> new jakarta.ws.rs.NotAllowedException(Response.status(405).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(405, new jakarta.ws.rs.NotAllowedException("sample", Response.status(405).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertThrows(java.lang.IllegalArgumentException.class, () -> new jakarta.ws.rs.NotAllowedException("sample", Response.status(405).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertThrows(java.lang.IllegalArgumentException.class, () -> new jakarta.ws.rs.NotAllowedException("sample", Response.status(405).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(405, new jakarta.ws.rs.NotAllowedException("sample", "sample", new java.lang.String[]{"sample", "sample", "sample"}).getResponse().getStatus());
        assertEquals(405, new jakarta.ws.rs.NotAllowedException("sample", new IllegalArgumentException("cause"), new java.lang.String[]{"sample", "sample", "sample"}).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotAllowedException("sample", new IllegalArgumentException("cause"), new java.lang.String[]{"sample", "sample", "sample"}).getCause().getMessage());
        assertEquals(405, new jakarta.ws.rs.NotAllowedException(new IllegalArgumentException("cause"), new java.lang.String[]{"sample", "sample", "sample"}).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotAllowedException(new IllegalArgumentException("cause"), new java.lang.String[]{"sample", "sample", "sample"}).getCause().getMessage());
    }

    @Test
    void checkNotAuthorizedException() throws Exception {
        assertEquals(401, new jakarta.ws.rs.NotAuthorizedException(Response.status(401).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(401, new jakarta.ws.rs.NotAuthorizedException(Response.status(401).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotAuthorizedException(Response.status(401).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(401, new jakarta.ws.rs.NotAuthorizedException("sample", Response.status(401).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(401, new jakarta.ws.rs.NotAuthorizedException("sample", Response.status(401).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotAuthorizedException("sample", Response.status(401).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(401, new jakarta.ws.rs.NotAuthorizedException("sample", "data", new java.lang.Object[]{"data", "data", "data"}).getResponse().getStatus());
        assertEquals(401, new jakarta.ws.rs.NotAuthorizedException("sample", new IllegalArgumentException("cause"), "data", new java.lang.Object[]{"data", "data", "data"}).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotAuthorizedException("sample", new IllegalArgumentException("cause"), "data", new java.lang.Object[]{"data", "data", "data"}).getCause().getMessage());
        assertEquals(401, new jakarta.ws.rs.NotAuthorizedException(new IllegalArgumentException("cause"), "data", new java.lang.Object[]{"data", "data", "data"}).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotAuthorizedException(new IllegalArgumentException("cause"), "data", new java.lang.Object[]{"data", "data", "data"}).getCause().getMessage());
    }

    @Test
    void checkNotFoundException() throws Exception {
        assertEquals(404, new jakarta.ws.rs.NotFoundException().getResponse().getStatus());
        assertEquals(404, new jakarta.ws.rs.NotFoundException(Response.status(404).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotFoundException(Response.status(404).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(404, new jakarta.ws.rs.NotFoundException("sample").getResponse().getStatus());
        assertEquals(404, new jakarta.ws.rs.NotFoundException("sample", Response.status(404).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(404, new jakarta.ws.rs.NotFoundException("sample", new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotFoundException("sample", new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(404, new jakarta.ws.rs.NotFoundException(new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotFoundException(new IllegalArgumentException("cause")).getCause().getMessage());
    }

    @Test
    void checkNotSupportedException() throws Exception {
        assertEquals(415, new jakarta.ws.rs.NotSupportedException().getResponse().getStatus());
        assertEquals(415, new jakarta.ws.rs.NotSupportedException(Response.status(415).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(415, new jakarta.ws.rs.NotSupportedException(Response.status(415).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotSupportedException(Response.status(415).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(415, new jakarta.ws.rs.NotSupportedException("sample", Response.status(415).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(415, new jakarta.ws.rs.NotSupportedException("sample", Response.status(415).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotSupportedException("sample", Response.status(415).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(415, new jakarta.ws.rs.NotSupportedException("sample", new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotSupportedException("sample", new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(415, new jakarta.ws.rs.NotSupportedException(new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.NotSupportedException(new IllegalArgumentException("cause")).getCause().getMessage());
    }

    @Test
    void checkRedirectionException() throws Exception {
        assertEquals(302, new jakarta.ws.rs.RedirectionException(Response.Status.fromStatusCode(302), java.net.URI.create("https://example.org/item")).getResponse().getStatus());
        assertEquals(302, new jakarta.ws.rs.RedirectionException(Response.status(302).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(302, new jakarta.ws.rs.RedirectionException("sample", 302, java.net.URI.create("https://example.org/item")).getResponse().getStatus());
        assertEquals(302, new jakarta.ws.rs.RedirectionException("sample", Response.Status.fromStatusCode(302), java.net.URI.create("https://example.org/item")).getResponse().getStatus());
        assertEquals(302, new jakarta.ws.rs.RedirectionException("sample", Response.status(302).location(URI.create("https://example.org")).build()).getResponse().getStatus());
    }

    @Test
    void checkServerErrorException() throws Exception {
        assertEquals(500, new jakarta.ws.rs.ServerErrorException(500, new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ServerErrorException(500, new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.ServerErrorException(Response.Status.fromStatusCode(500)).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.ServerErrorException(Response.Status.fromStatusCode(500), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ServerErrorException(Response.Status.fromStatusCode(500), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.ServerErrorException(Response.status(500).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.ServerErrorException(Response.status(500).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ServerErrorException(Response.status(500).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.ServerErrorException("sample", 500).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.ServerErrorException("sample", 500, new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ServerErrorException("sample", 500, new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.ServerErrorException("sample", Response.Status.fromStatusCode(500)).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.ServerErrorException("sample", Response.Status.fromStatusCode(500), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ServerErrorException("sample", Response.Status.fromStatusCode(500), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.ServerErrorException("sample", Response.status(500).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.ServerErrorException("sample", Response.status(500).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ServerErrorException("sample", Response.status(500).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
    }

    @Test
    void checkServiceUnavailableException() throws Exception {
        assertEquals(503, new jakarta.ws.rs.ServiceUnavailableException(Response.status(503).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ServiceUnavailableException(Response.status(503).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(503, new jakarta.ws.rs.ServiceUnavailableException("sample").getResponse().getStatus());
        assertEquals(503, new jakarta.ws.rs.ServiceUnavailableException("sample", Response.status(503).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(503, new jakarta.ws.rs.ServiceUnavailableException("sample", Response.status(503).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ServiceUnavailableException("sample", Response.status(503).location(URI.create("https://example.org")).build(), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(503, new jakarta.ws.rs.ServiceUnavailableException("sample", new Date(100000L)).getResponse().getStatus());
        assertEquals(503, new jakarta.ws.rs.ServiceUnavailableException("sample", new Date(100000L), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ServiceUnavailableException("sample", new Date(100000L), new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(503, new jakarta.ws.rs.ServiceUnavailableException(new Date(100000L)).getResponse().getStatus());
        assertEquals(503, new jakarta.ws.rs.ServiceUnavailableException(new Date(100000L), new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.ServiceUnavailableException(new Date(100000L), new IllegalArgumentException("cause")).getCause().getMessage());
    }

    @Test
    void checkWebApplicationException() throws Exception {
        assertEquals(500, new jakarta.ws.rs.WebApplicationException().getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException(500).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException(Response.Status.fromStatusCode(500)).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException("sample").getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException("sample", 500).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException("sample", Response.Status.fromStatusCode(500)).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException("sample", Response.status(500).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException("sample", new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.WebApplicationException("sample", new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException("sample", new IllegalArgumentException("cause"), 500).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.WebApplicationException("sample", new IllegalArgumentException("cause"), 500).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException("sample", new IllegalArgumentException("cause"), Response.Status.fromStatusCode(500)).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.WebApplicationException("sample", new IllegalArgumentException("cause"), Response.Status.fromStatusCode(500)).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException("sample", new IllegalArgumentException("cause"), Response.status(500).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.WebApplicationException("sample", new IllegalArgumentException("cause"), Response.status(500).location(URI.create("https://example.org")).build()).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException(new IllegalArgumentException("cause")).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.WebApplicationException(new IllegalArgumentException("cause")).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException(new IllegalArgumentException("cause"), 500).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.WebApplicationException(new IllegalArgumentException("cause"), 500).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException(new IllegalArgumentException("cause"), Response.Status.fromStatusCode(500)).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.WebApplicationException(new IllegalArgumentException("cause"), Response.Status.fromStatusCode(500)).getCause().getMessage());
        assertEquals(500, new jakarta.ws.rs.WebApplicationException(new IllegalArgumentException("cause"), Response.status(500).location(URI.create("https://example.org")).build()).getResponse().getStatus());
        assertEquals("cause", new jakarta.ws.rs.WebApplicationException(new IllegalArgumentException("cause"), Response.status(500).location(URI.create("https://example.org")).build()).getCause().getMessage());
    }

    @Test
    void checkEntity() throws Exception {
        assertEquals("text/plain", Entity.text("data").entity("data", MediaType.TEXT_PLAIN_TYPE, new java.lang.annotation.Annotation[0]).getMediaType().toString());
        assertEquals("text/plain", Entity.text("data").entity("data", new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.US, "gzip")).getMediaType().toString());
        assertEquals(false, Entity.text("data").equals("data"));
        assertEquals("application/x-www-form-urlencoded", Entity.text("data").form(new Form("q", "a b")).getMediaType().toString());
        assertEquals("application/x-www-form-urlencoded", Entity.text("data").form(new MultivaluedHashMap<String, String>()).getMediaType().toString());
    }

    @Test
    void checkCookie() throws Exception {
        assertEquals("sample:sample", new jakarta.ws.rs.core.Cookie("sample", "sample").getName() + ":" + new jakarta.ws.rs.core.Cookie("sample", "sample").getValue());
        assertEquals("sample:sample", new jakarta.ws.rs.core.Cookie("sample", "sample", "sample", "sample").getName() + ":" + new jakarta.ws.rs.core.Cookie("sample", "sample", "sample", "sample").getValue());
        assertEquals("example.org", new Cookie("key", "value", "/", "example.org").getDomain());
    }

    @Test
    void jakarta_ws_rs_core_Link_Builder() throws Exception {
        assertEquals("https://example.org/first", Link.fromUri("https://example.org/first").baseUri("https://example.org/item").build().getUri().toString());
        assertEquals("https://example.org/item", Link.fromUri("https://example.org/first").link(Link.fromUri("https://example.org/item").build()).build().getUri().toString());
        assertThrows(java.lang.IllegalArgumentException.class, () -> Link.fromUri("https://example.org/first").link("https://example.org/item").build().getUri());
        assertEquals("https://example.org/item", Link.fromUri("https://example.org/first").uri(java.net.URI.create("https://example.org/item")).build().getUri().toString());
        assertEquals("https://example.org/item", Link.fromUri("https://example.org/first").uriBuilder(UriBuilder.fromUri("https://example.org/item")).build().getUri().toString());
    }

    @Test
    void checkNewCookie() throws Exception {
        assertEquals("a:b", new jakarta.ws.rs.core.NewCookie(new Cookie("a", "b"), "sample", 1, (Date) null, true, true).getName() + ":" + new jakarta.ws.rs.core.NewCookie(new Cookie("a", "b"), "sample", 1, (Date) null, true, true).getValue());
        assertEquals("a:b", new jakarta.ws.rs.core.NewCookie(new Cookie("a", "b"), "sample", 1, true).getName() + ":" + new jakarta.ws.rs.core.NewCookie(new Cookie("a", "b"), "sample", 1, true).getValue());
        assertEquals("sample:sample", new jakarta.ws.rs.core.NewCookie("sample", "sample").getName() + ":" + new jakarta.ws.rs.core.NewCookie("sample", "sample").getValue());
        assertEquals("sample:sample", new jakarta.ws.rs.core.NewCookie("sample", "sample", "sample", "sample", 1, "sample", 1, (Date) null, true, true).getName() + ":" + new jakarta.ws.rs.core.NewCookie("sample", "sample", "sample", "sample", 1, "sample", 1, (Date) null, true, true).getValue());
        assertEquals("sample:sample", new jakarta.ws.rs.core.NewCookie("sample", "sample", "sample", "sample", 1, "sample", 1, (Date) null, true, true, NewCookie.SameSite.LAX).getName() + ":" + new jakarta.ws.rs.core.NewCookie("sample", "sample", "sample", "sample", 1, "sample", 1, (Date) null, true, true, NewCookie.SameSite.LAX).getValue());
        assertEquals("sample:sample", new jakarta.ws.rs.core.NewCookie("sample", "sample", "sample", "sample", 1, "sample", 1, true).getName() + ":" + new jakarta.ws.rs.core.NewCookie("sample", "sample", "sample", "sample", 1, "sample", 1, true).getValue());
        assertEquals("sample:sample", new jakarta.ws.rs.core.NewCookie("sample", "sample", "sample", "sample", "sample", 1, true).getName() + ":" + new jakarta.ws.rs.core.NewCookie("sample", "sample", "sample", "sample", "sample", 1, true).getValue());
        assertEquals("sample:sample", new jakarta.ws.rs.core.NewCookie("sample", "sample", "sample", "sample", "sample", 1, true, true).getName() + ":" + new jakarta.ws.rs.core.NewCookie("sample", "sample", "sample", "sample", "sample", 1, true, true).getValue());
        assertEquals("key=value;Version=1;Comment=comment;Domain=example.org;Path=/;Max-Age=5;Secure", new NewCookie("key", "value", "/", "example.org", "comment", 5, true).toString());
    }

    @Test
    void checkResponse() throws Exception {
        assertEquals(100000L, Response.ok().lastModified(new Date(100000L)).build().getLastModified().getTime());
        assertEquals(406, jakarta.ws.rs.core.Response.notAcceptable(java.util.List.of()).build().getStatus());
        assertEquals(304, jakarta.ws.rs.core.Response.notModified().build().getStatus());
        assertEquals(304, jakarta.ws.rs.core.Response.notModified("sample").build().getStatus());
        assertEquals(200, jakarta.ws.rs.core.Response.ok("data", new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.US, "gzip")).build().getStatus());
        assertEquals(202, jakarta.ws.rs.core.Response.status(Response.Status.ACCEPTED).build().getStatus());
        assertEquals(202, jakarta.ws.rs.core.Response.status((Response.StatusType) Response.Status.ACCEPTED).build().getStatus());
    }

    @Test
    void checkResponseBuilder() throws Exception {
        assertEquals(true, Response.ok("initial").allow(Set.of("POST")).build().getAllowedMethods().contains("POST"));
        assertEquals("https://example.org/item", Response.ok("initial").contentLocation(java.net.URI.create("https://example.org/item")).build().getHeaderString("Content-Location"));
        assertEquals("en", Response.ok("initial").encoding("en").build().getHeaderString("Content-Encoding"));
        assertEquals("data", Response.ok("initial").entity("data", new java.lang.annotation.Annotation[0]).build().getEntity());
        assertNull(Response.ok("initial").expires(new Date(100000L)).build().getDate());
        assertEquals("en", Response.ok("initial").language("en").build().getLanguage().getLanguage());
        assertEquals(100000L, Response.ok("initial").lastModified(new Date(100000L)).build().getLastModified().getTime());
        assertEquals("<en>; rel=\"en\"", Response.ok("initial").link("en", "en").build().getHeaderString("Link"));
        assertEquals("https://example.org/item", Response.ok("initial").location(java.net.URI.create("https://example.org/item")).build().getLocation().toString());
        assertEquals(299, Response.ok("initial").status(299, "en").build().getStatus());
        assertEquals(202, Response.ok("initial").status((Response.StatusType) Response.Status.ACCEPTED).build().getStatus());
        assertEquals("v1", Response.ok("initial").tag(new EntityTag("v1")).build().getEntityTag().getValue());
        assertEquals("text/plain", Response.ok("initial").variant(new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.US, "gzip")).build().getMediaType().toString());
        assertEquals(200, Response.ok("initial").variants(java.util.List.of()).build().getStatus());
        assertEquals(200, Response.ok("initial").variants(new jakarta.ws.rs.core.Variant[]{new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.US, "gzip"), new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.US, "gzip"), new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.US, "gzip")}).build().getStatus());
    }

    @Test
    void checkUriBuilder() throws Exception {
        assertEquals("https://example.org/x%20y", UriBuilder.fromUri("https://example.org/{id}").buildFromEncodedMap(Map.of("id", "x y")).toString());
        assertEquals("https://example.org/x%20y", UriBuilder.fromUri("https://example.org/{id}").buildFromMap(Map.of("id", "x y"), true).toString());
        assertEquals("https://example.org/path", jakarta.ws.rs.core.UriBuilder.fromLink(Link.fromUri("https://example.org/path").build()).build("a b").toASCIIString());
        assertEquals("https://example.org/path", jakarta.ws.rs.core.UriBuilder.fromUri("https://example.org/path").build("a b").toASCIIString());
        assertThrows(java.lang.IllegalArgumentException.class, () -> UriBuilder.fromUri("https://example.org/{id}").path(String.class).build("a b").toASCIIString());
        assertEquals("https://example.org/a%20b;item", UriBuilder.fromUri("https://example.org/{id}").replaceMatrix("item").build("a b").toASCIIString());
        assertEquals("https://example.org/a%20b?item", UriBuilder.fromUri("https://example.org/{id}").replaceQuery("item").build("a b").toASCIIString());
        assertEquals("https://example.org/data", UriBuilder.fromUri("https://example.org/{id}").resolveTemplate("id", "data", true).build("a b").toASCIIString());
        assertEquals("https://example.org/data", UriBuilder.fromUri("https://example.org/{id}").resolveTemplateFromEncoded("id", "data").build("a b").toASCIIString());
        assertEquals("https://example.org/x%20y", UriBuilder.fromUri("https://example.org/{id}").resolveTemplates(Map.of("id", "x y")).build("a b").toASCIIString());
        assertEquals("https://example.org/x%20y", UriBuilder.fromUri("https://example.org/{id}").resolveTemplates(Map.of("id", "x y"), true).build("a b").toASCIIString());
        assertEquals("https://example.org/x%20y", UriBuilder.fromUri("https://example.org/{id}").resolveTemplatesFromEncoded(Map.of("id", "x y")).build("a b").toASCIIString());
        assertThrows(java.lang.IllegalArgumentException.class, () -> UriBuilder.fromUri("https://example.org/{id}").schemeSpecificPart("item").build("a b").toASCIIString());
        assertEquals("https://example.org/path", UriBuilder.fromUri("https://example.org/{id}").uri("https://example.org/path").build("a b").toASCIIString());
        assertEquals("https://example.org/item", UriBuilder.fromUri("https://example.org/{id}").uri(java.net.URI.create("https://example.org/item")).build("a b").toASCIIString());
        assertEquals("https://item@example.org/a%20b", UriBuilder.fromUri("https://example.org/{id}").userInfo("item").build("a b").toASCIIString());
    }

    @Test
    void checkVariant() throws Exception {
        assertEquals("sample_SAMPLE_sample", new jakarta.ws.rs.core.Variant(MediaType.TEXT_PLAIN_TYPE, "sample", "sample", "sample", "sample").getLanguageString());
        assertEquals(3, new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.US, "gzip").languages(new java.util.Locale[]{java.util.Locale.ROOT, java.util.Locale.ROOT, java.util.Locale.ROOT}).build().size());
        assertEquals(3, new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.US, "gzip").mediaTypes(new jakarta.ws.rs.core.MediaType[]{MediaType.TEXT_PLAIN_TYPE, MediaType.TEXT_PLAIN_TYPE, MediaType.TEXT_PLAIN_TYPE}).build().size());
        assertEquals("Variant[mediaType=text/plain, language=en_US, encoding=gzip]", new Variant(MediaType.TEXT_PLAIN_TYPE, Locale.US, "gzip").toString());
    }

    @Test
    void checkVariantListBuilder() throws Exception {
        assertEquals(0, Variant.VariantListBuilder.newInstance().newInstance().build().size());
    }
}
