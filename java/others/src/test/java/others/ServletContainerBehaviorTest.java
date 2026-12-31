// SPDX-License-Identifier: Apache-2.0
package others;

import org.apache.catalina.connector.Request;
import org.glassfish.grizzly.http.HttpRequestPacket;
import org.glassfish.grizzly.http.server.Response;
import java.util.*;
import jakarta.servlet.*;
import jakarta.servlet.http.*;
import org.apache.catalina.core.ApplicationPushBuilder;
import org.apache.catalina.core.StandardContext;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ServletContainerBehaviorTest {
    private static StandardContext context() {
        var context = new StandardContext();
        context.setName("sample");
        context.setDisplayName("Sample application");
        context.setPath("/demo");
        return context;
    }

    @Test void contextTrackingConfigurationRejectsMixedSslAndCookieModes() {
        ServletContext application = context().getServletContext();
        assertEquals("Sample application", application.getServletContextName());
        application.setSessionTrackingModes(Set.of(SessionTrackingMode.COOKIE));
        assertEquals(Set.of(SessionTrackingMode.COOKIE), application.getEffectiveSessionTrackingModes());
        assertThrows(IllegalArgumentException.class, () -> application.setSessionTrackingModes(
                Set.of(SessionTrackingMode.COOKIE, SessionTrackingMode.SSL)));
        assertEquals(Set.of(SessionTrackingMode.COOKIE), application.getEffectiveSessionTrackingModes());
    }

    @Test void invalidRegistrationNamesLeaveTheContextUnchanged() {
        ServletContext application = context().getServletContext();
        for (String name : Arrays.asList("", null)) {
            assertThrows(IllegalArgumentException.class, () -> application.addServlet(name, (Servlet) null));
            assertThrows(IllegalArgumentException.class, () -> application.addFilter(name, (Filter) null));
        }
        assertTrue(application.getServletRegistrations().isEmpty());
        assertTrue(application.getFilterRegistrations().isEmpty());
    }

    @SuppressWarnings("removal")
    @Test void legacyCommentIsIndependentOfSessionCookieIdentity() {
        SessionCookieConfig cookie = context().getSessionCookieConfig();
        cookie.setName("LOCAL");
        cookie.setComment("legacy");
        assertEquals("legacy", cookie.getComment());
        assertEquals("LOCAL", cookie.getName());
        assertEquals("legacy", cookie.getAttribute("Comment"));
    }

    private static Request request() {
        var app = context();
        var packet = HttpRequestPacket.builder().uri("/demo/home").build();
        var grizzly = new org.glassfish.grizzly.http.server.Request() {
            public HttpRequestPacket getRequest() { return packet; }
            public Response getResponse() {
                return new Response() {
                    public org.glassfish.grizzly.http.Cookie[] getCookies() {
                        return new org.glassfish.grizzly.http.Cookie[0];
                    }
                };
            }
        };
        return new Request() {
            public org.glassfish.grizzly.http.server.Request getGrizzlyRequest() { return grizzly; }
            public StandardContext getContext() { return app; }
            public ServletContext getServletContext() { return app.getServletContext(); }
            public String getContextPath() { return "/demo"; }
            public StringBuffer getRequestURL() { return new StringBuffer("http://localhost/demo/home"); }
            public String getQueryString() { return null; }
            public String getRemoteUser() { return null; }
            public HttpSession getSession(boolean create) { return null; }
            public String getRequestedSessionId() { return "initial"; }
            public boolean isRequestedSessionIdFromCookie() { return true; }
            public boolean isRequestedSessionIdFromURL() { return false; }
            public Cookie[] getCookies() { return null; }
        };
    }

    @Test void pushBuilderKeepsHeadersAndStateWithoutSendingAPush() {
        PushBuilder builder = new ApplicationPushBuilder(request());
        assertEquals("GET", builder.getMethod());
        assertSame(builder, builder.path("asset.css").queryString("v=3").sessionId("replacement"));
        assertEquals("/demo/asset.css", builder.getPath());
        assertEquals("v=3", builder.getQueryString());
        assertEquals("replacement", builder.getSessionId());
        builder.addHeader("X-Page", "home");
        assertEquals("home", builder.getHeader("X-Page"));
        assertTrue(builder.getHeaderNames().stream().anyMatch("X-Page"::equalsIgnoreCase));
        builder.removeHeader("X-Page");
        assertNull(builder.getHeader("X-Page"));
        assertThrows(IllegalArgumentException.class, () -> builder.method("POST"));
        assertEquals("GET", builder.getMethod());
    }

    @Test void multipartHeadersPreserveDuplicatesAndSupportCaseInsensitiveLookup() throws Exception {
        var headersType = Class.forName("org.apache.catalina.fileupload.PartHeaders");
        var constructor = headersType.getDeclaredConstructor();
        constructor.setAccessible(true);
        var headers = constructor.newInstance();
        var add = headersType.getDeclaredMethod("addHeader", String.class, String.class);
        add.setAccessible(true);
        add.invoke(headers, "X-Label", "a");
        add.invoke(headers, "X-Label", "b");
        var partType = Class.forName("org.apache.catalina.fileupload.PartItem");
        var create = partType.getDeclaredConstructor(org.apache.catalina.fileupload.Multipart.class,
                headersType, String.class, String.class, boolean.class, String.class, String.class);
        create.setAccessible(true);
        var multipart = new org.apache.catalina.fileupload.Multipart(request(), "", 4096L, 4096L, 1024);
        Part part = (Part) create.newInstance(multipart, headers, "file", "text/plain", true, "memo.txt", "UTF-8");
        assertEquals("text/plain", part.getContentType());
        assertEquals("a", part.getHeader("x-label"));
        assertEquals(List.of("a", "b"), List.copyOf(part.getHeaders("X-Label")));
        assertEquals(1, part.getHeaderNames().size());
        assertTrue(part.getHeaders("missing").isEmpty());
    }

    @Test void dynamicFilterRegistrationRetainsSettingsAndRejectsDuplicateNames() {
        ServletContext app = context();
        Filter filter = (request, response, chain) -> chain.doFilter(request, response);
        var registration = InvocationEvidence.observed(FilterRegistration.Dynamic.class,
                app.addFilter("audit", filter));
        registration.setAsyncSupported(true);
        assertTrue(registration.setInitParameter("tag", "original"));
        assertFalse(registration.setInitParameter("tag", "replacement"));
        registration.addMappingForUrlPatterns(EnumSet.of(DispatcherType.REQUEST), false, "/api/*");
        assertEquals("original", app.getFilterRegistration("audit").getInitParameter("tag"));
        assertTrue(registration.getUrlPatternMappings().contains("/api/*"));
        assertNull(app.addFilter("audit", filter));
    }
}
