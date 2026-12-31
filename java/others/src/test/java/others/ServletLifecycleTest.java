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
        GenericServlet servlet = new GenericServlet() {
            public void init() { events.add(getServletName()); }
            public void service(ServletRequest request, ServletResponse response) { events.add("service"); }
        };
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
        HttpFilter filter = new HttpFilter() {};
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
}
