// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.servlet.*;
import jakarta.servlet.http.*;
import java.lang.reflect.Proxy;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ServletDelegationTest {
    // Only the container boundary is a test double. Each wrapper is the
    // real Servlet implementation and must preserve the call and arguments.
    private final List<String> calls = new ArrayList<>();
    private Object[] arguments;

    private <T> T container(Class<T> type) {
        return type.cast(Proxy.newProxyInstance(type.getClassLoader(), new Class<?>[]{type},
                (proxy, method, args) -> {
                    calls.add(method.getName());
                    arguments = args == null ? new Object[0] : args;
                    Class<?> result = method.getReturnType();
                    if (result == boolean.class) return true;
                    if (result == int.class) return 123;
                    if (result == long.class) return 456L;
                    if (result == String.class) return "reply";
                    if (result == String[].class) return new String[]{"sample"};
                    if (result == Locale.class) return Locale.JAPAN;
                    if (result == Collection.class) return List.of();
                    if (result == Enumeration.class) return Collections.enumeration(List.of("key"));
                    return null;
                }));
    }

    private void forwarded(String method, Object... args) {
        assertEquals(List.of(method), calls);
        assertArrayEquals(args, arguments);
    }

    @Test
    void servletRequestWrapperGetAsyncContext61428() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertNull(wrapper.getAsyncContext());
        forwarded("getAsyncContext");
    }

    @Test
    void servletRequestWrapperGetAttributeNames61430() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals("key", wrapper.getAttributeNames().nextElement());
        forwarded("getAttributeNames");
    }

    @Test
    void servletRequestWrapperGetCharacterEncoding61431() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals("reply", wrapper.getCharacterEncoding());
        forwarded("getCharacterEncoding");
    }

    @Test
    void servletRequestWrapperGetContentLengthLong61433() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals(456L, wrapper.getContentLengthLong());
        forwarded("getContentLengthLong");
    }

    @Test
    void servletRequestWrapperGetContentType61434() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals("reply", wrapper.getContentType());
        forwarded("getContentType");
    }

    @Test
    void servletRequestWrapperGetLocalAddr61437() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals("reply", wrapper.getLocalAddr());
        forwarded("getLocalAddr");
    }

    @Test
    void servletRequestWrapperGetLocalPort61439() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals(123, wrapper.getLocalPort());
        forwarded("getLocalPort");
    }

    @Test
    void servletRequestWrapperGetLocale61440() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals(Locale.JAPAN, wrapper.getLocale());
        forwarded("getLocale");
    }

    @Test
    void servletRequestWrapperGetLocales61441() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals("key", wrapper.getLocales().nextElement());
        forwarded("getLocales");
    }

    @Test
    void servletRequestWrapperGetParameter61442() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals("reply", wrapper.getParameter("sample"));
        forwarded("getParameter", "sample");
    }

    @Test
    void servletRequestWrapperGetParameterMap61443() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertNull(wrapper.getParameterMap());
        forwarded("getParameterMap");
    }

    @Test
    void servletRequestWrapperGetParameterNames61444() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals("key", wrapper.getParameterNames().nextElement());
        forwarded("getParameterNames");
    }

    @Test
    void servletRequestWrapperGetParameterValues61445() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertArrayEquals(new String[]{"sample"}, wrapper.getParameterValues("sample"));
        forwarded("getParameterValues", "sample");
    }

    @Test
    void servletRequestWrapperGetReader61448() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertNull(wrapper.getReader());
        forwarded("getReader");
    }

    @Test
    void servletRequestWrapperGetRemoteAddr61450() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals("reply", wrapper.getRemoteAddr());
        forwarded("getRemoteAddr");
    }

    @Test
    void servletRequestWrapperGetRemoteHost61451() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals("reply", wrapper.getRemoteHost());
        forwarded("getRemoteHost");
    }

    @Test
    void servletRequestWrapperGetRemotePort61452() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals(123, wrapper.getRemotePort());
        forwarded("getRemotePort");
    }

    @Test
    void servletRequestWrapperGetRequest61453() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertSame(target, wrapper.getRequest());
        assertTrue(calls.isEmpty());
    }

    @Test
    void servletRequestWrapperGetScheme61456() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals("reply", wrapper.getScheme());
        forwarded("getScheme");
    }

    @Test
    void servletRequestWrapperGetServerName61457() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals("reply", wrapper.getServerName());
        forwarded("getServerName");
    }

    @Test
    void servletRequestWrapperGetServerPort61458() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals(123, wrapper.getServerPort());
        forwarded("getServerPort");
    }

    @Test
    void servletRequestWrapperGetServletContext61460() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertNull(wrapper.getServletContext());
        forwarded("getServletContext");
    }

    @Test
    void servletRequestWrapperIsAsyncStarted61461() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals(true, wrapper.isAsyncStarted());
        forwarded("isAsyncStarted");
    }

    @Test
    void servletRequestWrapperIsAsyncSupported61462() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals(true, wrapper.isAsyncSupported());
        forwarded("isAsyncSupported");
    }

    @Test
    void servletRequestWrapperIsSecure61463() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        assertEquals(true, wrapper.isSecure());
        forwarded("isSecure");
    }

    @Test
    void servletRequestWrapperRemoveAttribute61466() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        wrapper.removeAttribute("sample");
        forwarded("removeAttribute", "sample");
    }

    @Test
    void servletRequestWrapperSetCharacterEncoding61468() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        wrapper.setCharacterEncoding("sample");
        forwarded("setCharacterEncoding", "sample");
    }

    @Test
    void servletRequestWrapperSetCharacterEncoding61469() throws Exception {
        ServletRequest target = container(ServletRequest.class);
        var wrapper = new ServletRequestWrapper(target);
        wrapper.setCharacterEncoding(java.nio.charset.StandardCharsets.UTF_8);
        forwarded("setCharacterEncoding", java.nio.charset.StandardCharsets.UTF_8);
    }

    @Test
    void servletResponseWrapperGetBufferSize61494() throws Exception {
        ServletResponse target = container(ServletResponse.class);
        var wrapper = new ServletResponseWrapper(target);
        assertEquals(123, wrapper.getBufferSize());
        forwarded("getBufferSize");
    }

    @Test
    void servletResponseWrapperGetCharacterEncoding61495() throws Exception {
        ServletResponse target = container(ServletResponse.class);
        var wrapper = new ServletResponseWrapper(target);
        assertEquals("reply", wrapper.getCharacterEncoding());
        forwarded("getCharacterEncoding");
    }

    @Test
    void servletResponseWrapperGetContentType61496() throws Exception {
        ServletResponse target = container(ServletResponse.class);
        var wrapper = new ServletResponseWrapper(target);
        assertEquals("reply", wrapper.getContentType());
        forwarded("getContentType");
    }

    @Test
    void servletResponseWrapperGetLocale61497() throws Exception {
        ServletResponse target = container(ServletResponse.class);
        var wrapper = new ServletResponseWrapper(target);
        assertEquals(Locale.JAPAN, wrapper.getLocale());
        forwarded("getLocale");
    }

    @Test
    void servletResponseWrapperGetResponse61499() throws Exception {
        ServletResponse target = container(ServletResponse.class);
        var wrapper = new ServletResponseWrapper(target);
        assertSame(target, wrapper.getResponse());
        assertTrue(calls.isEmpty());
    }

    @Test
    void servletResponseWrapperIsCommitted61501() throws Exception {
        ServletResponse target = container(ServletResponse.class);
        var wrapper = new ServletResponseWrapper(target);
        assertEquals(true, wrapper.isCommitted());
        forwarded("isCommitted");
    }

    @Test
    void servletResponseWrapperSetBufferSize61506() throws Exception {
        ServletResponse target = container(ServletResponse.class);
        var wrapper = new ServletResponseWrapper(target);
        wrapper.setBufferSize(2);
        forwarded("setBufferSize", 2);
    }

    @Test
    void servletResponseWrapperSetCharacterEncoding61507() throws Exception {
        ServletResponse target = container(ServletResponse.class);
        var wrapper = new ServletResponseWrapper(target);
        wrapper.setCharacterEncoding("sample");
        forwarded("setCharacterEncoding", "sample");
    }

    @Test
    void servletResponseWrapperSetCharacterEncoding61508() throws Exception {
        ServletResponse target = container(ServletResponse.class);
        var wrapper = new ServletResponseWrapper(target);
        wrapper.setCharacterEncoding(java.nio.charset.StandardCharsets.UTF_8);
        forwarded("setCharacterEncoding", java.nio.charset.StandardCharsets.UTF_8);
    }

    @Test
    void servletResponseWrapperSetContentLengthLong61510() throws Exception {
        ServletResponse target = container(ServletResponse.class);
        var wrapper = new ServletResponseWrapper(target);
        wrapper.setContentLengthLong(2L);
        forwarded("setContentLengthLong", 2L);
    }

    @Test
    void servletResponseWrapperSetLocale61512() throws Exception {
        ServletResponse target = container(ServletResponse.class);
        var wrapper = new ServletResponseWrapper(target);
        wrapper.setLocale(Locale.US);
        forwarded("setLocale", Locale.US);
    }

    @Test
    void httpServletRequestWrapperAuthenticate61729() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        HttpServletResponse response = container(HttpServletResponse.class);
        assertEquals(true, wrapper.authenticate(response));
        forwarded("authenticate", response);
    }

    @Test
    void httpServletRequestWrapperChangeSessionId61730() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals("reply", wrapper.changeSessionId());
        forwarded("changeSessionId");
    }

    @Test
    void httpServletRequestWrapperGetAuthType61731() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals("reply", wrapper.getAuthType());
        forwarded("getAuthType");
    }

    @Test
    void httpServletRequestWrapperGetCookies61733() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertNull(wrapper.getCookies());
        forwarded("getCookies");
    }

    @Test
    void httpServletRequestWrapperGetHeader61735() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals("reply", wrapper.getHeader("sample"));
        forwarded("getHeader", "sample");
    }

    @Test
    void httpServletRequestWrapperGetHeaderNames61736() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals("key", wrapper.getHeaderNames().nextElement());
        forwarded("getHeaderNames");
    }

    @Test
    void httpServletRequestWrapperGetHeaders61737() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals("key", wrapper.getHeaders("sample").nextElement());
        forwarded("getHeaders", "sample");
    }

    @Test
    void httpServletRequestWrapperGetIntHeader61739() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals(123, wrapper.getIntHeader("sample"));
        forwarded("getIntHeader", "sample");
    }

    @Test
    void httpServletRequestWrapperGetMethod61740() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals("reply", wrapper.getMethod());
        forwarded("getMethod");
    }

    @Test
    void httpServletRequestWrapperGetPart61741() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertNull(wrapper.getPart("sample"));
        forwarded("getPart", "sample");
    }

    @Test
    void httpServletRequestWrapperGetParts61742() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals(List.of(), wrapper.getParts());
        forwarded("getParts");
    }

    @Test
    void httpServletRequestWrapperGetQueryString61745() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals("reply", wrapper.getQueryString());
        forwarded("getQueryString");
    }

    @Test
    void httpServletRequestWrapperGetRemoteUser61746() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals("reply", wrapper.getRemoteUser());
        forwarded("getRemoteUser");
    }

    @Test
    void httpServletRequestWrapperGetRequestURL61748() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertNull(wrapper.getRequestURL());
        forwarded("getRequestURL");
    }

    @Test
    void httpServletRequestWrapperGetRequestedSessionId61749() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals("reply", wrapper.getRequestedSessionId());
        forwarded("getRequestedSessionId");
    }

    @Test
    void httpServletRequestWrapperGetSession61751() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertNull(wrapper.getSession());
        forwarded("getSession");
    }

    @Test
    void httpServletRequestWrapperGetSession61752() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertNull(wrapper.getSession(true));
        forwarded("getSession", true);
    }

    @Test
    void httpServletRequestWrapperGetUserPrincipal61754() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertNull(wrapper.getUserPrincipal());
        forwarded("getUserPrincipal");
    }

    @Test
    void httpServletRequestWrapperIsRequestedSessionIdFromCookie61755() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals(true, wrapper.isRequestedSessionIdFromCookie());
        forwarded("isRequestedSessionIdFromCookie");
    }

    @Test
    void httpServletRequestWrapperIsRequestedSessionIdFromURL61756() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals(true, wrapper.isRequestedSessionIdFromURL());
        forwarded("isRequestedSessionIdFromURL");
    }

    @Test
    void httpServletRequestWrapperIsRequestedSessionIdValid61758() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertEquals(true, wrapper.isRequestedSessionIdValid());
        forwarded("isRequestedSessionIdValid");
    }

    @Test
    void httpServletRequestWrapperLogin61761() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        wrapper.login("sample", "sample");
        forwarded("login", "sample", "sample");
    }

    @Test
    void httpServletRequestWrapperLogout61762() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        wrapper.logout();
        forwarded("logout");
    }

    @Test
    void httpServletRequestWrapperNewPushBuilder61763() throws Exception {
        HttpServletRequest target = container(HttpServletRequest.class);
        var wrapper = new HttpServletRequestWrapper(target);
        assertNull(wrapper.newPushBuilder());
        forwarded("newPushBuilder");
    }

    @Test
    void httpServletResponseWrapperAddCookie61839() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        Cookie cookie = new Cookie("key", "value");
        wrapper.addCookie(cookie);
        forwarded("addCookie", cookie);
    }

    @Test
    void httpServletResponseWrapperAddDateHeader61840() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        wrapper.addDateHeader("sample", 2L);
        forwarded("addDateHeader", "sample", 2L);
    }

    @Test
    void httpServletResponseWrapperAddIntHeader61842() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        wrapper.addIntHeader("sample", 2);
        forwarded("addIntHeader", "sample", 2);
    }

    @Test
    void httpServletResponseWrapperEncodeRedirectURL61844() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        assertEquals("reply", wrapper.encodeRedirectURL("sample"));
        forwarded("encodeRedirectURL", "sample");
    }

    @Test
    void httpServletResponseWrapperEncodeURL61846() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        assertEquals("reply", wrapper.encodeURL("sample"));
        forwarded("encodeURL", "sample");
    }

    @Test
    void httpServletResponseWrapperGetHeader61848() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        assertEquals("reply", wrapper.getHeader("sample"));
        forwarded("getHeader", "sample");
    }

    @Test
    void httpServletResponseWrapperGetHeaderNames61849() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        assertEquals(List.of(), wrapper.getHeaderNames());
        forwarded("getHeaderNames");
    }

    @Test
    void httpServletResponseWrapperGetHeaders61850() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        assertEquals(List.of(), wrapper.getHeaders("sample"));
        forwarded("getHeaders", "sample");
    }

    @Test
    void httpServletResponseWrapperSendRedirect61855() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        wrapper.sendRedirect("sample");
        forwarded("sendRedirect", "sample");
    }

    @Test
    void httpServletResponseWrapperSendRedirect61856() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        wrapper.sendRedirect("sample", 2);
        forwarded("sendRedirect", "sample", 2);
    }

    @Test
    void httpServletResponseWrapperSendRedirect61857() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        wrapper.sendRedirect("sample", 2, true);
        forwarded("sendRedirect", "sample", 2, true);
    }

    @Test
    void httpServletResponseWrapperSendRedirect61858() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        wrapper.sendRedirect("sample", true);
        forwarded("sendRedirect", "sample", true);
    }

    @Test
    void httpServletResponseWrapperSetIntHeader61861() throws Exception {
        HttpServletResponse target = container(HttpServletResponse.class);
        var wrapper = new HttpServletResponseWrapper(target);
        wrapper.setIntHeader("sample", 2);
        forwarded("setIntHeader", "sample", 2);
    }
}
