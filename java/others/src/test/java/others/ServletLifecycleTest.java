// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.servlet.*;
import jakarta.servlet.http.*;
import java.io.*;
import java.lang.reflect.Proxy;
import java.util.*;
import org.junit.jupiter.api.Test;
import static java.nio.charset.StandardCharsets.ISO_8859_1;
import static org.junit.jupiter.api.Assertions.*;

class ServletLifecycleTest {
    private static class Bytes extends ServletOutputStream {
        Bytes() { super(); }
        private final ByteArrayOutputStream output = new ByteArrayOutputStream();
        public void write(int b) { output.write(b); }
        public boolean isReady() { return true; }
        public void setWriteListener(WriteListener listener) { throw new UnsupportedOperationException(); }
        String text() { return output.toString(ISO_8859_1); }
    }

    @Test
    void outputUsesLatinOneAndHttpLineEndings() throws IOException {
        Bytes bytes = new Bytes();
        ServletOutputStream stream = bytes;
        stream.print('é');
        stream.print(true);
        stream.print(-7);
        stream.print(12L);
        stream.print(1.5f);
        stream.print(2.25d);
        stream.println();
        stream.println('A');
        stream.println(false);
        stream.println(3);
        stream.println(4L);
        stream.println(5.5f);
        stream.println(6.25d);
        stream.println("end");
        assertEquals("étrue-7121.52.25\r\nA\r\nfalse\r\n3\r\n4\r\n5.5\r\n6.25\r\nend\r\n", bytes.text());
        assertThrows(CharConversionException.class, () -> stream.print('Ω'));
    }

    private final List<String> events = new ArrayList<>();

    private <T> T endpoint(Class<T> type) {
        return type.cast(Proxy.newProxyInstance(type.getClassLoader(), new Class<?>[]{type},
                (proxy, method, args) -> switch (method.getName()) {
                    case "getServletName", "getFilterName" -> "sample";
                    case "getInitParameter" -> "value";
                    case "getInitParameterNames" -> Collections.enumeration(List.of("key"));
                    case "getMethod" -> "POST";
                    case "getProtocol" -> "HTTP/1.1";
                    case "sendError" -> { events.add("error " + args[0]); yield null; }
                    default -> throw new AssertionError("Unexpected call " + method);
                }));
    }

    @Test
    void genericServletInstallsConfigurationBeforeInit() throws Exception {
        class Configured extends GenericServlet {
            Configured() { super(); }
            public void init() throws ServletException {
                super.init();
                events.add(getServletName());
            }
            public void service(ServletRequest request, ServletResponse response) { events.add("service"); }
        }
        GenericServlet servlet = new Configured();
        servlet.init(endpoint(ServletConfig.class));
        ServletConfig config = servlet;
        assertEquals("sample", config.getServletName());
        assertEquals("value", config.getInitParameter("key"));
        assertEquals("key", config.getInitParameterNames().nextElement());
        assertEquals("", servlet.getServletInfo());
        servlet.service(endpoint(ServletRequest.class), endpoint(ServletResponse.class));
        servlet.destroy();
        assertEquals(List.of("sample", "service"), events);
    }

    @Test
    void httpDispatchHonorsTheRequestMethodAndRejectsNonHttpCalls() throws Exception {
        HttpServlet servlet = new HttpServlet() {
            protected void doPost(HttpServletRequest req, HttpServletResponse res) { events.add("POST"); }
        };
        servlet.init(endpoint(ServletConfig.class));
        ServletRequest request = endpoint(HttpServletRequest.class);
        ServletResponse response = endpoint(HttpServletResponse.class);
        servlet.service(request, response);
        assertEquals(List.of("POST"), events);
        assertThrows(ServletException.class, () -> servlet.service(endpoint(ServletRequest.class), response));
        HttpServlet defaults = new HttpServlet() {};
        defaults.init(endpoint(ServletConfig.class));
        defaults.service(request, response);
        assertEquals(List.of("POST", "error 405"), events);
    }

    @Test
    void filterDelegatesToTheChainOnlyForHttpInputs() throws Exception {
        class Passthrough extends HttpFilter { Passthrough() { super(); } }
        HttpFilter filter = new Passthrough();
        Filter api = filter;
        FilterConfig config = endpoint(FilterConfig.class);
        api.init(config);
        assertSame(config, filter.getFilterConfig());
        var request = endpoint(HttpServletRequest.class);
        var response = endpoint(HttpServletResponse.class);
        FilterChain chain = (req, res) -> {
            assertSame(request, req);
            assertSame(response, res);
            events.add("passed");
        };
        filter.doFilter((ServletRequest) request, response, chain);
        assertThrows(ServletException.class, () -> filter.doFilter(endpoint(ServletRequest.class), response, chain));
        api.destroy();
        assertEquals(List.of("passed"), events);
    }

    @Test
    void asyncEventDistinguishesSuppliedObjectsFromDefaults() {
        var originalRequest = endpoint(ServletRequest.class);
        var originalResponse = endpoint(ServletResponse.class);
        var context = (AsyncContext) Proxy.newProxyInstance(AsyncContext.class.getClassLoader(),
                new Class<?>[]{AsyncContext.class}, (proxy, method, args) -> switch (method.getName()) {
                    case "getRequest" -> originalRequest;
                    case "getResponse" -> originalResponse;
                    default -> throw new AssertionError("Unexpected call " + method);
                });
        AsyncEvent defaults = new AsyncEvent(context);
        assertSame(context, defaults.getAsyncContext());
        assertSame(originalRequest, defaults.getSuppliedRequest());
        assertSame(originalResponse, defaults.getSuppliedResponse());
        var request = endpoint(ServletRequest.class);
        var response = endpoint(ServletResponse.class);
        AsyncEvent event = new AsyncEvent(context, request, response);
        assertSame(request, event.getSuppliedRequest());
        assertSame(response, event.getSuppliedResponse());
        assertNull(event.getThrowable());
    }

    private static class Defaults extends HttpServlet {
        Defaults() { super(); }
        void trace(HttpServletRequest request, HttpServletResponse response) throws IOException, ServletException {
            super.doTrace(request, response);
        }
        void handle(String verb, HttpServletRequest input, HttpServletResponse output)
                throws IOException, ServletException {
            switch (verb) {
                case "GET" -> super.doGet(input, output);
                case "POST" -> super.doPost(input, output);
                case "PUT" -> super.doPut(input, output);
                case "DELETE" -> super.doDelete(input, output);
                default -> throw new IllegalArgumentException(verb);
            }
        }
    }

    @Test void unsupportedMethodsReportErrorsAccordingToProtocol() throws Exception {
        var defaults = new Defaults();
        var output = endpoint(HttpServletResponse.class);
        var current = endpoint(HttpServletRequest.class);
        var legacy = new HttpServletRequestWrapper(current) {
            @Override public String getProtocol() { return "HTTP/1.0"; }
        };
        for (var verb : List.of("GET", "POST", "PUT", "DELETE")) {
            events.clear();
            defaults.handle(verb, current, output);
            defaults.handle(verb, legacy, output);
            assertEquals(List.of("error 405", "error 400"), events, verb);
        }
    }

    @Test void wrappedResponsePassesTrailerSupplierThroughWithoutEagerEvaluation() {
        var target = (HttpServletResponse) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[]{HttpServletResponse.class}, new java.lang.reflect.InvocationHandler() {
                    private Object trailers;
                    public Object invoke(Object proxy, java.lang.reflect.Method method, Object[] args) {
                        return switch (method.getName()) {
                            case "setTrailerFields" -> { trailers = args[0]; yield null; }
                            case "getTrailerFields" -> trailers;
                            default -> throw new AssertionError(method);
                        };
                    }
                });
        HttpServletResponse response = new HttpServletResponseWrapper(target);
        response.setTrailerFields(() -> Map.of("X-Count", Integer.toString(events.size())));
        events.add("written");
        assertEquals(Map.of("X-Count", "1"), response.getTrailerFields().get());
    }

    @Test void traceReflectsPublicHeaderValuesAndOmitsPrivateHeaders() throws Exception {
        var headers = new LinkedHashMap<String, List<String>>();
        headers.put("X-Label", List.of("east", "west"));
        headers.put("Cookie", List.of("sample=private"));
        headers.put("Authorization", List.of("private"));
        var request = new HttpServletRequestWrapper(endpoint(HttpServletRequest.class)) {
            public String getMethod() { return "TRACE"; }
            public String getRequestURI() { return "/items"; }
            public Enumeration<String> getHeaderNames() { return Collections.enumeration(headers.keySet()); }
            public String getHeader(String name) { return headers.get(name).getFirst(); }
            public Enumeration<String> getHeaders(String name) { return Collections.enumeration(headers.get(name)); }
        };
        var body = new Bytes();
        var response = new HttpServletResponseWrapper(endpoint(HttpServletResponse.class)) {
            public ServletOutputStream getOutputStream() { return body; }
            public void setContentType(String type) { events.add(type); }
            public void setContentLength(int length) { events.add(Integer.toString(length)); }
        };
        new Defaults().trace(request, response);
        String result = body.text();
        assertTrue(result.startsWith("TRACE /items HTTP/1.1\r\n"));
        assertTrue(result.contains("east"));
        assertTrue(result.contains("west"));
        assertFalse(result.contains("private"));
        assertEquals(List.of("message/http", Integer.toString(result.length())), events);
    }

    @Test void genericFilterInitializesWithConfigBeforeDelegating() throws Exception {
        class Tracker extends GenericFilter {
            Tracker() { super(); }
            @Override public void init() throws ServletException {
                super.init();
                events.add(getFilterName());
            }
            @Override public void doFilter(ServletRequest req, ServletResponse res, FilterChain chain)
                    throws IOException, ServletException {
                events.add("filter");
                chain.doFilter(req, res);
            }
        }
        GenericFilter filter = new Tracker();
        FilterConfig config = endpoint(FilterConfig.class);
        filter.init(config);
        assertSame(config, filter.getFilterConfig());
        filter.doFilter(endpoint(ServletRequest.class), endpoint(ServletResponse.class),
                (request, response) -> events.add("chain"));
        assertEquals(List.of("sample", "filter", "chain"), events);
    }

    @Test void asyncWrapperPreservesTheRequestAndResponsePassedByTheCaller() {
        var context = endpoint(AsyncContext.class);
        var response = endpoint(ServletResponse.class);
        ServletRequest request = (ServletRequest) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[]{ServletRequest.class}, (proxy, method, args) -> {
                    if (method.getName().equals("startAsync")) {
                        assertInstanceOf(ServletRequestWrapper.class, args[0]);
                        assertSame(response, args[1]);
                        events.add("started");
                        return context;
                    }
                    if (method.getName().equals("getAsyncContext")) return context;
                    throw new AssertionError(method);
                });
        var wrapper = new ServletRequestWrapper(request);
        assertSame(context, wrapper.startAsync(wrapper, response));
        assertSame(request.getAsyncContext(), wrapper.getAsyncContext());
        assertEquals(List.of("started"), events);
    }
}
