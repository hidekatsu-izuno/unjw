package jetck;

import jakarta.servlet.http.Cookie;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;

import static org.junit.jupiter.api.Assertions.*;

class CookieTest {
    private static Cookie create(String name) {
        return new Cookie(name, "blue");
    }

    private static Cookie withAge(int seconds) {
        Cookie cookie = create("theme");
        cookie.setMaxAge(seconds);
        return cookie;
    }

    private static Cookie copyWithAttributes() {
        Cookie cookie = create("theme");
        cookie.setPath("/settings");
        cookie.setAttribute("SameSite", "Strict");
        cookie.setSecure(true);
        cookie.setHttpOnly(true);
        return (Cookie) cookie.clone();
    }

    @Test
    void newCookieHasSessionDefaults() {
        Cookie cookie = create("theme");
        assertEquals("theme", cookie.getName());
        assertEquals("blue", cookie.getValue());
        assertEquals(-1, cookie.getMaxAge());
        assertFalse(cookie.getSecure());
        assertFalse(cookie.isHttpOnly());
    }

    @ParameterizedTest
    @ValueSource(strings = {"", "bad;name", "two words", "x=y"})
    void rejectsInvalidNames(String name) {
        assertThrows(IllegalArgumentException.class, () -> create(name));
    }

    @ParameterizedTest
    @ValueSource(ints = {90, 0, -1})
    void maxAgeSupportsExpiryDeletionAndSessionLifetime(int seconds) {
        Cookie cookie = withAge(seconds);
        assertEquals(seconds, cookie.getMaxAge());
        assertEquals(seconds < 0 ? null : Integer.toString(seconds), cookie.getAttribute("Max-Age"));
    }

    @Test
    void negativeMaxAgeClearsPreviousLifetime() {
        Cookie cookie = withAge(90);
        cookie.setMaxAge(-1);
        assertEquals(-1, cookie.getMaxAge());
        assertNull(cookie.getAttribute("Max-Age"));
        cookie.setMaxAge(0);
        cookie.setAttribute("max-age", "-2");
        assertEquals(-1, cookie.getMaxAge());
        assertFalse(cookie.getAttributes().containsKey("Max-Age"));
    }

    @Test
    void cloneRetainsPathAndFlags() {
        Cookie copy = copyWithAttributes();
        assertEquals("/settings", copy.getPath());
        assertTrue(copy.getSecure());
        assertTrue(copy.isHttpOnly());
    }

    @Test
    void attributeLookupAndRemovalIgnoreCase() {
        Cookie copy = copyWithAttributes();
        assertEquals("Strict", copy.getAttribute("samesite"));
        copy.setAttribute("SAMESITE", null);
        assertNull(copy.getAttribute("SameSite"));
        assertEquals("/settings", copy.getPath());
    }
}
