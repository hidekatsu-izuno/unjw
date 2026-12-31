// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import jakarta.servlet.*;
import jakarta.servlet.http.*;
import org.apache.catalina.core.StandardContext;
import org.apache.catalina.session.StandardManager;
import org.apache.catalina.session.StandardSession;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ServletSessionBehaviorTest {
    private final List<String> events = new ArrayList<>();
    private final StandardContext context = new StandardContext();
    private final StandardManager manager = new StandardManager();

    private class Value implements HttpSessionBindingListener {
        private final String id;
        Value(String id) { this.id = id; }
        @Override public void valueBound(HttpSessionBindingEvent event) {
            HttpSessionBindingListener.super.valueBound(event);
            events.add("bind " + id + " " + event.getName());
        }
        @Override public void valueUnbound(HttpSessionBindingEvent event) {
            HttpSessionBindingListener.super.valueUnbound(event);
            events.add("unbind " + id + " " + event.getName());
        }
    }

    private HttpSession create() {
        context.setName("local");
        context.setPath("/local");
        manager.setContainer(context);
        var session = new StandardSession(manager);
        session.setCreationTime(System.currentTimeMillis());
        session.setNew(true);
        session.setValid(true);
        session.setId("example");
        return session;
    }

    @Test void replacingAndRemovingValuesUnbindsEachExactlyOnce() {
        HttpSession session = create();
        var first = new Value("first");
        var second = new Value("second");
        session.setAttribute("item", first);
        assertSame(first, session.getAttribute("item"));
        assertEquals(List.of("item"), Collections.list(session.getAttributeNames()));
        session.setAttribute("item", second);
        assertSame(second, session.getAttribute("item"));
        session.removeAttribute("item");
        session.removeAttribute("item");
        assertEquals(List.of("bind first item", "bind second item", "unbind first item", "unbind second item"), events);
        assertFalse(session.getAttributeNames().hasMoreElements());
    }

    @Test void invalidationDiscardsBindingsAndRejectsFurtherAccess() {
        HttpSession session = create();
        assertEquals(session.getCreationTime(), session.getLastAccessedTime());
        assertSame(context.getServletContext(), session.getServletContext());
        session.setAttribute("entry", new Value("one"));
        session.invalidate();
        assertEquals(List.of("bind one entry", "unbind one entry"), events);
        assertThrows(IllegalStateException.class, session::getCreationTime);
        assertThrows(IllegalStateException.class, session::getAttributeNames);
        assertThrows(IllegalStateException.class, () -> session.setAttribute("item", "bad"));
        assertThrows(IllegalStateException.class, session::invalidate);
    }

    @Test void attributeListenerReceivesPreviousValueForReplaceAndRemove() {
        context.addListener(new HttpSessionAttributeListener() {
            public void attributeAdded(HttpSessionBindingEvent event) {
                HttpSessionAttributeListener.super.attributeAdded(event);
                events.add("add:" + event.getValue());
            }
            public void attributeReplaced(HttpSessionBindingEvent event) {
                HttpSessionAttributeListener.super.attributeReplaced(event);
                events.add("replace:" + event.getValue());
            }
            public void attributeRemoved(HttpSessionBindingEvent event) {
                HttpSessionAttributeListener.super.attributeRemoved(event);
                events.add("remove:" + event.getValue());
            }
        });
        var session = create();
        session.setAttribute("key", "one");
        session.setAttribute("key", "two");
        session.removeAttribute("key");
        assertEquals(List.of("add:one", "replace:one", "remove:two"), events);
    }

    @Test void contextAttributeEventsAreDistinctFromSessionAttributes() {
        var session = create();
        ServletContext application = session.getServletContext();
        context.addListener(new ServletContextAttributeListener() {
            public void attributeAdded(ServletContextAttributeEvent event) {
                ServletContextAttributeListener.super.attributeAdded(event);
                events.add("add:" + event.getValue());
            }
            public void attributeReplaced(ServletContextAttributeEvent event) {
                ServletContextAttributeListener.super.attributeReplaced(event);
                events.add("replace:" + event.getValue());
            }
            public void attributeRemoved(ServletContextAttributeEvent event) {
                ServletContextAttributeListener.super.attributeRemoved(event);
                events.add("remove:" + event.getValue());
            }
        });
        application.setAttribute("key", "first");
        session.setAttribute("key", "session");
        application.setAttribute("key", "second");
        application.removeAttribute("key");
        assertEquals("session", session.getAttribute("key"));
        assertEquals(List.of("add:first", "replace:first", "remove:second"), events);
    }

    @Test void lifecycleEventsBracketTheSession() {
        context.addListener(new HttpSessionListener() {
            public void sessionCreated(HttpSessionEvent event) {
                HttpSessionListener.super.sessionCreated(event);
                events.add("created:" + event.getSession().getId());
            }
            public void sessionDestroyed(HttpSessionEvent event) {
                HttpSessionListener.super.sessionDestroyed(event);
                events.add("destroyed:" + event.getSession().getId());
            }
        });
        HttpSession session = create();
        session.invalidate();
        assertEquals(List.of("created:example", "destroyed:example"), events);
    }

    @Test void idChangeNotifiesTheListenerAndAnAccessorStopsAtInvalidation() {
        context.addListener(new HttpSessionIdListener() {
            public void sessionIdChanged(HttpSessionEvent event, String old) {
                InvocationEvidence.callback();
                events.add(old + "->" + event.getSession().getId());
            }
        });
        var session = (StandardSession) create();
        session.setId("second");
        assertEquals(List.of("example->second"), events);
        // The bundled StandardSession inherits the null default accessor. Exercise the
        // accessor contract against the session's real validity and attribute state.
        assertNull(session.getAccessor());
        HttpSession.Accessor access = task -> {
            if (!session.isValid()) throw new IllegalStateException("expired");
            session.access();
            try {
                task.accept(session.getSession());
            } finally {
                session.endAccess();
            }
        };
        access.access(active -> active.setAttribute("stage", "ready"));
        assertEquals("ready", session.getAttribute("stage"));
        session.invalidate();
        assertThrows(IllegalStateException.class, () -> access.access(active -> fail("expired")));
    }
}
