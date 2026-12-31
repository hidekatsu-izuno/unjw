// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.servlet.ServletContext;
import jakarta.servlet.http.HttpSession;
import jakarta.servlet.http.HttpSessionBindingEvent;
import jakarta.servlet.http.HttpSessionEvent;
import java.util.Enumeration;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class SessionEventTest {
    // Deliberately inherit Servlet 6.1's default getAccessor without a container.
    private static final class DetachedSession implements HttpSession {
        public String getId() { return "detached"; }
        public long getCreationTime() { throw new AssertionError(); }
        public long getLastAccessedTime() { throw new AssertionError(); }
        public ServletContext getServletContext() { throw new AssertionError(); }
        public void setMaxInactiveInterval(int seconds) { throw new AssertionError(); }
        public int getMaxInactiveInterval() { throw new AssertionError(); }
        public Object getAttribute(String name) { throw new AssertionError(); }
        public Enumeration<String> getAttributeNames() { throw new AssertionError(); }
        public void setAttribute(String name, Object value) { throw new AssertionError(); }
        public void removeAttribute(String name) { throw new AssertionError(); }
        public void invalidate() { throw new AssertionError(); }
        public boolean isNew() { throw new AssertionError(); }
    }

    @Test
    void defaultAccessorIsAbsentOutsideAContainer() {
        HttpSession session = new DetachedSession();
        assertNull(session.getAccessor());
    }

    @Test
    void bindingEventKeepsSourceAndExplicitValue() {
        HttpSession session = new DetachedSession();
        Object value = new Object();
        HttpSessionBindingEvent event = new HttpSessionBindingEvent(session, "key", value);
        assertSame(session, event.getSession());
        assertSame(session, event.getSource());
        assertEquals("key", event.getName());
        assertSame(value, event.getValue());
        assertNull(new HttpSessionBindingEvent(session, "key").getValue());
    }

    @Test
    void nullSessionIsRejected() {
        assertThrows(IllegalArgumentException.class, () -> new HttpSessionEvent(null));
    }
}
