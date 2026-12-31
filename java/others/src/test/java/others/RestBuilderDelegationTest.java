// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.ws.rs.core.*;
import jakarta.ws.rs.core.Response.ResponseBuilder;
import jakarta.ws.rs.core.Variant.VariantListBuilder;
import java.lang.annotation.Annotation;
import java.lang.reflect.Method;
import java.net.URI;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class RestBuilderDelegationTest {
    static class Page extends Link {
        final Link delegate;
        Page(Link link) { super(); delegate = link; }
        public URI getUri() { return delegate.getUri(); }
        public UriBuilder getUriBuilder() { return delegate.getUriBuilder(); }
        public String getRel() { return delegate.getRel(); }
        public List<String> getRels() { return delegate.getRels(); }
        public String getTitle() { return delegate.getTitle(); }
        public String getType() { return delegate.getType(); }
        public Map<String, String> getParams() { return delegate.getParams(); }
        public String toString() { return delegate.toString(); }
    }

    static class Reply extends Response {
        final Response delegate;
        Reply(Response response) { super(); delegate = response; }
        public int getStatus() { return delegate.getStatus(); }
        public Response.StatusType getStatusInfo() { return delegate.getStatusInfo(); }
        public Object getEntity() { return delegate.getEntity(); }
        public <T> T readEntity(Class<T> type) { return delegate.readEntity(type); }
        public <T> T readEntity(GenericType<T> type) { return delegate.readEntity(type); }
        public <T> T readEntity(Class<T> type, Annotation[] annotations) {
            return delegate.readEntity(type, annotations);
        }
        public <T> T readEntity(GenericType<T> type, Annotation[] annotations) {
            return delegate.readEntity(type, annotations);
        }
        public boolean hasEntity() { return delegate.hasEntity(); }
        public boolean bufferEntity() { return delegate.bufferEntity(); }
        public void close() { delegate.close(); }
        public MediaType getMediaType() { return delegate.getMediaType(); }
        public Locale getLanguage() { return delegate.getLanguage(); }
        public int getLength() { return delegate.getLength(); }
        public Set<String> getAllowedMethods() { return delegate.getAllowedMethods(); }
        public Map<String, NewCookie> getCookies() { return delegate.getCookies(); }
        public EntityTag getEntityTag() { return delegate.getEntityTag(); }
        public Date getDate() { return delegate.getDate(); }
        public Date getLastModified() { return delegate.getLastModified(); }
        public URI getLocation() { return delegate.getLocation(); }
        public Set<Link> getLinks() { return delegate.getLinks(); }
        public boolean hasLink(String value) { return delegate.hasLink(value); }
        public Link getLink(String value) { return delegate.getLink(value); }
        public Link.Builder getLinkBuilder(String value) { return delegate.getLinkBuilder(value); }
        public MultivaluedMap<String, Object> getMetadata() { return delegate.getMetadata(); }
        public MultivaluedMap<String, String> getStringHeaders() { return delegate.getStringHeaders(); }
        public String getHeaderString(String value) { return delegate.getHeaderString(value); }
    }

    static class Responses extends Response.ResponseBuilder {
        final Response.ResponseBuilder delegate;
        Responses(ResponseBuilder builder) { super(); delegate = builder; }
        Responses() { this(newInstance()); }
        public Response build() { return new Reply(delegate.build()); }
        public Response.ResponseBuilder clone() { return new Responses(delegate.clone()); }
        public Response.ResponseBuilder status(int status) { delegate.status(status); return this; }
        public Response.ResponseBuilder status(int status, String reason) {
            delegate.status(status, reason); return this;
        }
        public Response.ResponseBuilder entity(Object value) { delegate.entity(value); return this; }
        public Response.ResponseBuilder entity(Object value, Annotation[] annotations) {
            delegate.entity(value, annotations); return this;
        }
        public Response.ResponseBuilder allow(String... value) { delegate.allow(value); return this; }
        public Response.ResponseBuilder allow(Set<String> value) { delegate.allow(value); return this; }
        public Response.ResponseBuilder cacheControl(CacheControl value) { delegate.cacheControl(value); return this; }
        public Response.ResponseBuilder encoding(String value) { delegate.encoding(value); return this; }
        public Response.ResponseBuilder header(String name, Object value) { delegate.header(name, value); return this; }
        public Response.ResponseBuilder replaceAll(MultivaluedMap<String, Object> value) {
            delegate.replaceAll(value); return this;
        }
        public Response.ResponseBuilder language(String value) { delegate.language(value); return this; }
        public Response.ResponseBuilder language(Locale value) { delegate.language(value); return this; }
        public Response.ResponseBuilder type(MediaType value) { delegate.type(value); return this; }
        public Response.ResponseBuilder type(String value) { delegate.type(value); return this; }
        public Response.ResponseBuilder variant(Variant value) { delegate.variant(value); return this; }
        public Response.ResponseBuilder contentLocation(URI value) { delegate.contentLocation(value); return this; }
        public Response.ResponseBuilder cookie(NewCookie... value) { delegate.cookie(value); return this; }
        public Response.ResponseBuilder expires(Date value) { delegate.expires(value); return this; }
        public Response.ResponseBuilder lastModified(Date value) { delegate.lastModified(value); return this; }
        public Response.ResponseBuilder location(URI value) { delegate.location(value); return this; }
        public Response.ResponseBuilder tag(EntityTag value) { delegate.tag(value); return this; }
        public Response.ResponseBuilder tag(String value) { delegate.tag(value); return this; }
        public Response.ResponseBuilder variants(Variant... value) { delegate.variants(value); return this; }
        public Response.ResponseBuilder variants(List<Variant> value) { delegate.variants(value); return this; }
        public Response.ResponseBuilder links(Link... value) { delegate.links(value); return this; }
        public Response.ResponseBuilder link(URI uri, String rel) { delegate.link(uri, rel); return this; }
        public Response.ResponseBuilder link(String uri, String rel) { delegate.link(uri, rel); return this; }
    }

    static class Variants extends Variant.VariantListBuilder {
        final Variant.VariantListBuilder delegate;
        Variants() { super(); delegate = Variant.VariantListBuilder.newInstance(); }
        public List<Variant> build() { return delegate.build(); }
        public Variant.VariantListBuilder add() { delegate.add(); return this; }
        public Variant.VariantListBuilder languages(Locale... value) { delegate.languages(value); return this; }
        public Variant.VariantListBuilder encodings(String... value) { delegate.encodings(value); return this; }
        public Variant.VariantListBuilder mediaTypes(MediaType... value) { delegate.mediaTypes(value); return this; }
    }

    static class Paths extends UriBuilder {
        final UriBuilder delegate;
        Paths(UriBuilder builder) { super(); delegate = builder; }
        Paths() { this(UriBuilder.fromPath("/items")); }
        public UriBuilder clone() { return new Paths(delegate.clone()); }
        public UriBuilder uri(URI value) { delegate.uri(value); return this; }
        public UriBuilder uri(String value) { delegate.uri(value); return this; }
        public UriBuilder scheme(String value) { delegate.scheme(value); return this; }
        public UriBuilder schemeSpecificPart(String value) { delegate.schemeSpecificPart(value); return this; }
        public UriBuilder userInfo(String value) { delegate.userInfo(value); return this; }
        public UriBuilder host(String value) { delegate.host(value); return this; }
        public UriBuilder port(int value) { delegate.port(value); return this; }
        public UriBuilder replacePath(String value) { delegate.replacePath(value); return this; }
        public UriBuilder path(String resource) { delegate.path(resource); return this; }
        public UriBuilder path(Class resource) { delegate.path(resource); return this; }
        public UriBuilder path(Class resource, String method) { delegate.path(resource, method); return this; }
        public UriBuilder path(Method resource) { delegate.path(resource); return this; }
        public UriBuilder segment(String... value) { delegate.segment(value); return this; }
        public UriBuilder replaceMatrix(String value) { delegate.replaceMatrix(value); return this; }
        public UriBuilder matrixParam(String name, Object... values) { delegate.matrixParam(name, values); return this; }
        public UriBuilder replaceMatrixParam(String value, Object... second) {
            delegate.replaceMatrixParam(value, second); return this;
        }
        public UriBuilder replaceQuery(String value) { delegate.replaceQuery(value); return this; }
        public UriBuilder queryParam(String key, Object... values) { delegate.queryParam(key, values); return this; }
        public UriBuilder replaceQueryParam(String value, Object... second) {
            delegate.replaceQueryParam(value, second); return this;
        }
        public UriBuilder fragment(String value) { delegate.fragment(value); return this; }
        public UriBuilder resolveTemplate(String name, Object value) {
            delegate.resolveTemplate(name, value); return this;
        }
        public UriBuilder resolveTemplate(String name, Object value, boolean encodeSlash) {
            delegate.resolveTemplate(name, value, encodeSlash); return this;
        }
        public UriBuilder resolveTemplateFromEncoded(String value, Object second) {
            delegate.resolveTemplateFromEncoded(value, second); return this;
        }
        public UriBuilder resolveTemplates(Map<String, Object> value) { delegate.resolveTemplates(value); return this; }
        public UriBuilder resolveTemplates(Map<String, Object> value, boolean second) {
            delegate.resolveTemplates(value, second); return this;
        }
        public UriBuilder resolveTemplatesFromEncoded(Map<String, Object> value) {
            delegate.resolveTemplatesFromEncoded(value); return this;
        }
        public URI buildFromMap(Map<String, ?> value) { return delegate.buildFromMap(value); }
        public URI buildFromMap(Map<String, ?> value, boolean second) { return delegate.buildFromMap(value, second); }
        public URI buildFromEncodedMap(Map<String, ?> value) { return delegate.buildFromEncodedMap(value); }
        public URI build(Object... values) { return delegate.build(values); }
        public URI build(Object[] values, boolean encodeSlash) { return delegate.build(values, encodeSlash); }
        public URI buildFromEncoded(Object... value) { return delegate.buildFromEncoded(value); }
        public String toTemplate() { return delegate.toTemplate(); }
    }


    @Test void responseClonesKeepIndependentStatusAndLinkMetadata() {
        Link next = new Page(Link.fromUri("https://example.invalid/page/2").rel("next").title("second").build());
        assertEquals("second", next.getTitle());
        assertEquals(List.of("next"), next.getRels());
        ResponseBuilder first = new Responses().status(202).entity("queued").links(next);
        var copy = first.clone().status(Response.Status.OK).entity("ready").header("X-Page", "2");
        try (var pending = first.build(); var ready = copy.build()) {
            assertEquals(Response.Status.Family.SUCCESSFUL, pending.getStatusInfo().getFamily());
            assertEquals(202, pending.getStatus());
            assertEquals(200, ready.getStatus());
            assertEquals("queued", pending.getEntity());
            assertEquals("ready", ready.getEntity());
            assertNull(pending.getHeaderString("X-Page"));
            assertEquals("2", ready.getHeaders().getFirst("X-Page"));
            assertEquals(next.getUri(), ready.getLink("next").getUri());
        }
    }

    @Test void variantBuilderExpandsEachGroupWithoutLeakingOldLanguages() {
        VariantListBuilder options = new Variants();
        var choices = options.mediaTypes(MediaType.APPLICATION_JSON_TYPE).languages(Locale.US, Locale.JAPAN)
                .add().mediaTypes(MediaType.TEXT_PLAIN_TYPE).languages(Locale.FRANCE).build();
        assertEquals(3, choices.size());
        assertEquals(Set.of(Locale.US, Locale.JAPAN, Locale.FRANCE),
                Set.copyOf(choices.stream().map(Variant::getLanguage).toList()));
        assertEquals(List.of(Locale.FRANCE), choices.stream()
                .filter(v -> MediaType.TEXT_PLAIN_TYPE.equals(v.getMediaType())).map(Variant::getLanguage).toList());
    }

    @Test void pathClonesRetainTemplatesAndEncodeOnlySuppliedComponents() {
        UriBuilder common = new Paths().path("{id}");
        UriBuilder search = common.clone().queryParam("q", "{label}");
        assertEquals("/items/a%2Fb", common.build("a/b").toASCIIString());
        assertEquals("/items/a%2Fb?q=x%26y", search.build("a/b", "x&y").toASCIIString());
        assertThrows(IllegalArgumentException.class, () -> search.build("a"));
        assertEquals("/items/{id}", common.toTemplate());
    }
}
