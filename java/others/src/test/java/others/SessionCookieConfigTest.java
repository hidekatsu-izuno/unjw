// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.servlet.SessionCookieConfig;
import org.apache.catalina.core.StandardContext;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SessionCookieConfigTest {
    @Test
    void cookieValuesRoundTripBeforeContextStartup() {
        SessionCookieConfig cookie = new StandardContext().getSessionCookieConfig();
        assertEquals(-1, cookie.getMaxAge());
        cookie.setName("APPID");
        cookie.setDomain("example.org");
        cookie.setPath("/app");
        cookie.setHttpOnly(true);
        cookie.setSecure(true);
        cookie.setMaxAge(3600);
        assertEquals("APPID", cookie.getName());
        assertEquals("example.org", cookie.getDomain());
        assertEquals("/app", cookie.getPath());
        assertTrue(cookie.isHttpOnly());
        assertTrue(cookie.isSecure());
        assertEquals(3600, cookie.getMaxAge());
        cookie.setMaxAge(0);
        assertEquals(0, cookie.getMaxAge());
    }

    @Test
    void customAttributesCanBeReadAndRemoved() {
        SessionCookieConfig cookie = new StandardContext().getSessionCookieConfig();
        cookie.setAttribute("SameSite", "Lax");
        assertEquals("Lax", cookie.getAttribute("SameSite"));
        assertEquals("Lax", cookie.getAttributes().get("SameSite"));
        cookie.setAttribute("SameSite", null);
        assertNull(cookie.getAttribute("SameSite"));
    }
}
