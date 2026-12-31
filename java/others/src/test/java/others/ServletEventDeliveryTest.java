// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.servlet.*;
import jakarta.servlet.http.*;
import java.lang.reflect.Proxy;
import java.util.*;
import org.apache.catalina.Loader;
import org.apache.catalina.connector.Request;
import org.apache.catalina.connector.Response;
import org.apache.catalina.core.StandardContext;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ServletEventDeliveryTest {
    private final List<String> events = new ArrayList<>();

    private static class Application extends StandardContext {
        Application() {
            setName("test");
            setPath("/test");
        }
        public Loader getLoader() {
            return (Loader) Proxy.newProxyInstance(getClass().getClassLoader(), new Class<?>[]{Loader.class},
                    (proxy, method, args) -> method.getName().equals("getClassLoader") ?
                            getClass().getClassLoader() : null);
        }
    }

    private static class LocalRequest extends Request {
        LocalRequest(Application app) {
            context = app;
            servletContext = app.getServletContext();
        }
    }

    private class Audit implements ServletRequestListener, ServletRequestAttributeListener {
        public void requestInitialized(ServletRequestEvent event) {
            InvocationEvidence.callback();
            events.add("begin");
        }
        public void requestDestroyed(ServletRequestEvent event) {
            InvocationEvidence.callback();
            events.add("end");
        }
        public void attributeAdded(ServletRequestAttributeEvent event) {
            InvocationEvidence.callback();
            events.add("added:" + event.getValue());
        }
        public void attributeReplaced(ServletRequestAttributeEvent event) {
            InvocationEvidence.callback();
            events.add("replaced:" + event.getValue());
        }
        public void attributeRemoved(ServletRequestAttributeEvent event) {
            InvocationEvidence.callback();
            events.add("removed:" + event.getValue());
        }
    }

    @Test void startupInstallsListenersBeforeRequestAndRemovalReportsPreviousValue() throws Exception {
        var app = new Application();
        var request = new LocalRequest(app);
        ServletContextListener lifecycle = new ServletContextListener() {
            public void contextInitialized(ServletContextEvent e) {
                events.add("start:" + e.getServletContext().getContextPath());
            }
            public void contextDestroyed(ServletContextEvent e) {
                events.add("stop:" + e.getServletContext().getContextPath());
            }
        };
        ServletContainerInitializer initializer = (types, context) -> {
            if (types.contains(Audit.class)) context.addListener(new Audit());
        };
        initializer.onStartup(Set.of(Audit.class), app);
        var event = new ServletContextEvent(app.getServletContext());
        lifecycle.contextInitialized(event);
        app.fireRequestInitializedEvent(request);
        request.setAttribute("key", "one");
        request.setAttribute("key", "two");
        request.removeAttribute("key");
        request.removeAttribute("key");
        app.fireRequestDestroyedEvent(request);
        lifecycle.contextDestroyed(event);
        assertEquals(List.of("start:/test", "begin", "added:one", "replaced:one",
                "removed:two", "end", "stop:/test"), events);
    }

    private class Observer implements AsyncListener {
        final List<AsyncEvent> seen = new ArrayList<>();
        public void onStartAsync(AsyncEvent event) {
            InvocationEvidence.callback();
            seen.add(event);
            events.add("start");
        }
        public void onComplete(AsyncEvent event) {
            InvocationEvidence.callback();
            seen.add(event);
            events.add("complete");
        }
        public void onTimeout(AsyncEvent event) {
            InvocationEvidence.callback();
            seen.add(event);
            events.add("timeout");
        }
        public void onError(AsyncEvent event) {
            InvocationEvidence.callback();
            seen.add(event);
            events.add("error");
        }
    }

    // Exercise GlassFish's dispatch queue directly, without scheduling an HTTP request or a timer.
    @Test void restartingAsyncClearsOldListenersAndPreservesTheSuppliedRequest() throws Exception {
        var request = new LocalRequest(new Application());
        var statuses = new ArrayList<Integer>();
        var response = (HttpServletResponse) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[]{HttpServletResponse.class}, (proxy, method, args) -> {
                    if (method.getName().equals("setStatus")) statuses.add((int) args[0]);
                    return null;
                });
        var type = Class.forName("org.apache.catalina.connector.AsyncContextImpl");
        var ctor = type.getDeclaredConstructor(Request.class, ServletRequest.class,
                Response.class, ServletResponse.class, boolean.class);
        ctor.setAccessible(true);
        var context = (AsyncContext) ctor.newInstance(request, request, null, response, false);
        var kind = Class.forName(type.getName() + "$AsyncEventType");
        var dispatch = type.getDeclaredMethod("notifyAsyncListeners", kind, Throwable.class);
        dispatch.setAccessible(true);
        var kinds = new HashMap<String, Object>();
        for (var value : kind.getEnumConstants()) kinds.put(((Enum<?>) value).name(), value);
        var initial = new Observer();
        context.addListener(initial, request, response);
        var original = Thread.currentThread().getContextClassLoader();
        dispatch.invoke(context, kinds.get("START_ASYNC"), null);
        var current = new Observer();
        context.addListener(current, request, response);
        dispatch.invoke(context, kinds.get("TIMEOUT"), null);
        var error = new IllegalStateException("failed");
        dispatch.invoke(context, kinds.get("ERROR"), error);
        dispatch.invoke(context, kinds.get("COMPLETE"), null);
        assertSame(original, Thread.currentThread().getContextClassLoader());
        assertEquals(List.of("start", "timeout", "error", "complete"), events);
        assertEquals(1, initial.seen.size());
        assertEquals(3, current.seen.size());
        assertSame(request, current.seen.getFirst().getSuppliedRequest());
        assertSame(response, current.seen.getLast().getSuppliedResponse());
        assertSame(error, current.seen.get(1).getThrowable());
        assertNull(current.seen.getLast().getThrowable());
        // GlassFish resets the status before each listener invocation.
        assertEquals(List.of(200, 200, 200, 200), statuses);
    }

    @Test void failedStartupLogsTheOriginalExceptionAndPreventsPartialRegistration() {
        var errors = new ArrayList<Throwable>();
        ServletContext context = new Application() {
            public void log(String message, Throwable cause) {
                events.add(message);
                errors.add(cause);
            }
        };
        ServletContainerInitializer initializer = (types, app) -> {
            if (!types.contains(Audit.class)) {
                var error = new ServletException("missing listener");
                app.log("startup failed", error);
                throw error;
            }
            app.addListener(new Audit());
        };
        var failure = assertThrows(ServletException.class, () -> initializer.onStartup(Set.of(), context));
        assertSame(failure, errors.getFirst());
        assertEquals(List.of("startup failed"), events);
        assertTrue(((Application) context).getApplicationEventListeners().isEmpty());
    }
}
