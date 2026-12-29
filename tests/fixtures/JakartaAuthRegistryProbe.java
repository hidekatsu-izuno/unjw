import jakarta.security.auth.message.*;
import jakarta.security.auth.message.config.*;
import jakarta.security.auth.message.module.ServerAuthModule;
import java.util.HashMap;
import java.util.Map;
import javax.security.auth.Subject;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.*;
import java.io.IOException;
import javax.security.auth.callback.CallbackHandler;

@WebServlet("/registry")
public class JakartaAuthRegistryProbe extends HttpServlet {
    static class Provider implements AuthConfigProvider {
        public ClientAuthConfig getClientAuthConfig(String layer, String app, CallbackHandler h) {
            return null;
        }
        public ServerAuthConfig getServerAuthConfig(String layer, String app, CallbackHandler h) {
            return null;
        }
        public void refresh() {}
    }

    static void check(boolean ok, String label) {
        if (!ok) throw new AssertionError(label);
    }

    static class Info implements MessageInfo {
        private final Map<String, Object> values = new HashMap<>();
        public Map<String, Object> getMap() { return values; }
        public Object getRequestMessage() { return null; }
        public Object getResponseMessage() { return null; }
        public void setRequestMessage(Object value) {}
        public void setResponseMessage(Object value) {}
    }

    static class Module implements ServerAuthModule {
        boolean mandatory;
        int calls;
        CallbackHandler callback;

        public void initialize(MessagePolicy request, MessagePolicy response, CallbackHandler handler,
                               Map<String, Object> options) {
            mandatory = request.isMandatory();
            callback = handler;
            var policy = request.getTargetPolicies()[0].getProtectionPolicy();
            check(MessagePolicy.ProtectionPolicy.AUTHENTICATE_SENDER.equals(policy.getID()), "sender");
        }
        public Class<?>[] getSupportedMessageTypes() {
            return new Class<?>[]{HttpServletRequest.class, HttpServletResponse.class};
        }
        public AuthStatus validateRequest(MessageInfo info, Subject client, Subject service) {
            calls++;
            return AuthStatus.SUCCESS;
        }
        public AuthStatus secureResponse(MessageInfo info, Subject service) {
            calls++;
            return AuthStatus.SEND_SUCCESS;
        }
        public void cleanSubject(MessageInfo info, Subject subject) { calls++; }
    }

    static class MissingResponse extends Module {
        public Class<?>[] getSupportedMessageTypes() {
            return new Class<?>[]{HttpServletRequest.class, HttpServletRequest.class};
        }
    }

    private void exerciseModule(AuthConfigFactory f) throws AuthException {
        var ctx = getServletContext();
        var app = ctx.getVirtualServerName() + " " + ctx.getContextPath();
        Module module = new Module();
        System.err.println("registry test: module registration");
        String id = f.registerServerAuthModule(module, ctx);
        var registration = f.getRegistrationContext(id);
        check(app.equals(registration.getAppContext()), "app context");
        var provider = f.getConfigProvider("HttpServlet", app, null);
        try {
            f.registerServerAuthModule(new MissingResponse(), ctx);
            throw new AssertionError("missing response type");
        } catch (IllegalArgumentException expected) {
            check(f.getConfigProvider("HttpServlet", app, null) == provider, "preserved on error");
        }
        CallbackHandler handler = callbacks -> {};
        System.err.println("registry test: config lookup");
        var config = provider.getServerAuthConfig("HttpServlet", app, handler);
        check(config.isProtected() && app.equals(config.getAppContext()), "config");
        Info info = new Info();
        System.err.println("registry test: optional context");
        var optional = config.getAuthContextID(info);
        config.getAuthContext(optional, null, null);
        check(!module.mandatory && module.callback == handler, "optional");
        info.getMap().put("jakarta.security.auth.message.MessagePolicy.isMandatory", "TRUE");
        System.err.println("registry test: required context");
        var required = config.getAuthContextID(info);
        check(!required.equals(optional), "scope");
        var context = config.getAuthContext(required, null, null);
        check(module.mandatory, "mandatory");
        check(context.validateRequest(info, null, null) == AuthStatus.SUCCESS, "request");
        check(context.secureResponse(info, null) == AuthStatus.SEND_SUCCESS, "response");
        context.cleanSubject(info, null);
        check(module.calls == 3, "delegate");
        System.err.println("registry test: module removal");
        f.removeServerAuthModule(ctx);
        check(f.getRegistrationContext(id) == null, "module removed");
        f.registerServerAuthModule(module, ctx);
        String replacement = f.registerConfigProvider(fallback, "HttpServlet", app, "explicit");
        f.removeServerAuthModule(ctx);
        check(f.getConfigProvider("HttpServlet", app, null) == fallback, "preserve replacement");
        check(f.removeRegistration(replacement), "cleanup");
    }

    static class Watch implements RegistrationListener {
        int calls;
        public void notify(String layer, String app) {
            check("test".equals(layer) && "app".equals(app), "notification arguments");
            if (++calls == 1) AuthConfigFactory.getFactory().getConfigProvider(layer, app, this);
        }
    }

    private static final Provider fallback = new Provider();
    private static String global;

    protected void doGet(HttpServletRequest request, HttpServletResponse response) throws IOException {
        try {
            exerciseRegistry(request, response);
        } catch (Throwable failure) {
            response.setStatus(500);
            failure.printStackTrace();
        }
    }

    private void exerciseRegistry(HttpServletRequest request, HttpServletResponse response) throws IOException {
        System.err.println("registry test: registry lookup");
        AuthConfigFactory f = AuthConfigFactory.getFactory();
        check(f != null && f == AuthConfigFactory.getFactory(), "singleton");
        if (request.getParameter("cleanup") != null) {
            check(f.getConfigProvider("test", "app", null) == fallback, "retained");
            check(f.removeRegistration(global) && !f.removeRegistration(global), "remove");
            check(f.getRegistrationIDs(null).length == 0, "empty");
            var ctx = getServletContext();
            String id = f.registerServerAuthModule(new Module(), ctx);
            String app = ctx.getVirtualServerName() + " " + ctx.getContextPath();
            f.getConfigProvider("HttpServlet", app, (layer, name) -> {
                if (f.getRegistrationContext(id) == null) System.out.println("module-unregistered");
            });
            response.getWriter().print("removed");
            return;
        }
        try {
            exerciseModule(f);
        } catch (AuthException failure) {
            throw new IOException(failure);
        }
        System.err.println("registry test: listener notifications");
        Watch watch = new Watch();
        check(f.getConfigProvider("test", "app", watch) == null, "initial");
        f.getConfigProvider("test", new String("app"), watch);
        global = f.registerConfigProvider(fallback, null, null, "global");
        check(watch.calls == 1, "duplicate");
        Provider layer = new Provider();
        Provider app = new Provider();
        String byApp = f.registerConfigProvider(app, null, "app", "app");
        String byLayer = f.registerConfigProvider(layer, "test", null, "layer");
        check(watch.calls == 2, "reacquire");
        check(f.getConfigProvider("test", "app", watch) == app, "app before layer");
        f.registerConfigProvider(layer, "test", null, "layer replacement");
        check(watch.calls == 2, "unaffected listener");
        String exact = f.registerConfigProvider(null, "test", "app", "disabled");
        check(watch.calls == 3 && f.getConfigProvider("test", "app", null) == null, "mask");
        AuthConfigFactory.RegistrationContext snapshot = f.getRegistrationContext(exact);
        check(exact.equals(f.registerConfigProvider(layer, new String("test"), "app", "exact")), "stable id");
        check("disabled".equals(snapshot.getDescription()) && !snapshot.isPersistent(), "snapshot");
        check("test".equals(snapshot.getMessageLayer()) && "app".equals(snapshot.getAppContext()), "context");
        check(f.getRegistrationIDs(layer).length == 2 && f.getRegistrationIDs(null).length == 4, "ids");
        check(f.getConfigProvider("test", "app", null) == layer, "exact");
        f.getConfigProvider("test", "other", watch);
        f.getConfigProvider("test", "another", watch);
        check(f.detachListener(watch, "other", null).length == 0, "detach filter");
        String[] detached = f.detachListener(watch, null, null);
        check(detached.length == 1 && byLayer.equals(detached[0]), "unique detach");
        check(f.removeRegistration(exact) && f.getRegistrationContext(exact) == null, "forget");
        check(f.getConfigProvider("test", "app", null) == app, "restore app");
        check(f.removeRegistration(byApp) && f.getConfigProvider("test", "app", null) == layer, "restore layer");
        check(f.removeRegistration(byLayer) && watch.calls == 3, "one shot");
        System.err.println("registry test: registration complete");
        response.getWriter().print("registered");
    }
}
