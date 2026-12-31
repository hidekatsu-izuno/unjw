// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.ws.rs.core.*;
import jakarta.ws.rs.ext.*;
import java.lang.annotation.Annotation;
import java.lang.reflect.Type;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class RestBuilderPolicyTest {
    static class RequestCookie extends Cookie {
        RequestCookie(RequestBuilder source) { super(source); }
    }
    static class RequestBuilder extends Cookie.AbstractCookieBuilder<RequestBuilder> {
        RequestBuilder(String name) { super(name); }
        public Cookie build() { return new RequestCookie(this); }
    }
    static class ReplyCookie extends NewCookie {
        ReplyCookie(ReplyBuilder source) { super(source); }
    }
    static class ReplyBuilder extends NewCookie.AbstractNewCookieBuilder<ReplyBuilder> {
        ReplyBuilder(String name) { super(name); }
        ReplyBuilder(Cookie source) { super(source); }
        public NewCookie build() { return new ReplyCookie(this); }
    }

    @Test void replyCopiesRequestScopeAndFreezesTheCurrentExpiryPolicy() {
        Cookie.AbstractCookieBuilder<?> request = new RequestBuilder("view");
        Cookie incoming = request.value("compact").domain("example.invalid").path("/users").build();
        var builder = new ReplyBuilder(incoming);
        var session = builder.secure(true).httpOnly(true).sameSite(NewCookie.SameSite.LAX).maxAge(-1).build();
        var expired = builder.maxAge(0).build();
        assertEquals("compact", session.getValue());
        assertEquals("example.invalid", session.getDomain());
        assertEquals("/users", session.getPath());
        assertTrue(session.isHttpOnly());
        assertTrue(session.isSecure());
        assertEquals(NewCookie.SameSite.LAX, session.getSameSite());
        assertEquals(-1, session.getMaxAge());
        assertEquals(0, expired.getMaxAge());
        var fresh = new ReplyBuilder("view");
        fresh.value("wide");
        assertEquals("wide", fresh.build().getValue());
        assertNull(fresh.build().getDomain());
    }

    static class Parameters extends AbstractMultivaluedMap<String, String> {
        Parameters() { super(new LinkedHashMap<>()); }
        protected void addNull(List<String> values) { super.addNull(values); }
        protected void addFirstNull(List<String> values) { super.addFirstNull(values); }
    }

    @Test void inheritedNullHooksIgnoreMissingValuesAtEitherEnd() {
        var values = new Parameters();
        values.add("key", "middle");
        values.addFirst("key", null);
        values.add("key", null);
        assertEquals(List.of("middle"), values.get("key"));
        values.addFirst("key", "first");
        assertEquals(List.of("first", "middle"), values.get("key"));
    }

    record Key(int value) {}

    @ParamConverter.Lazy
    static class Keys implements ParamConverter<Key> {
        public Key fromString(String value) { return new Key(Integer.parseInt(value, 16)); }
        public String toString(Key value) { return Integer.toHexString(value.value()); }
    }

    static class Converters implements ParamConverterProvider {
        @SuppressWarnings("unchecked")
        public <T> ParamConverter<T> getConverter(Class<T> raw, Type type, Annotation[] annotations) {
            return raw == Key.class ? (ParamConverter<T>) new Keys() : null;
        }
    }

    @Test void converterHandlesOnlyTheRegisteredParameterType() {
        ParamConverterProvider provider = new Converters();
        assertNull(provider.getConverter(String.class, String.class, new Annotation[0]));
        var converter = provider.getConverter(Key.class, Key.class, new Annotation[0]);
        assertEquals(new Key(255), converter.fromString("ff"));
        assertEquals("100", converter.toString(new Key(256)));
        assertThrows(NumberFormatException.class, () -> converter.fromString("invalid"));
    }
}
