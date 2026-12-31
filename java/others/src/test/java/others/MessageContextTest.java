// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.reflect.Proxy;
import java.security.Principal;
import java.util.*;
import javax.security.auth.Subject;
import javax.security.auth.callback.CallbackHandler;
import jakarta.security.auth.message.*;
import jakarta.security.auth.message.callback.*;
import jakarta.security.auth.message.config.*;
import jakarta.security.auth.message.module.*;
import jakarta.servlet.http.*;
import org.glassfish.epicyro.config.servlet.HttpMessageInfo;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class MessageContextTest {
    private <T> T message(Class<T> type) {
        return type.cast(Proxy.newProxyInstance(getClass().getClassLoader(), new Class<?>[]{type},
                (proxy, method, args) -> { throw new UnsupportedOperationException(method.getName()); }));
    }

    @Test void replacingBothMessagesPreservesTheSharedExchangeMap() throws Exception {
        var request = message(HttpServletRequest.class);
        var response = message(HttpServletResponse.class);
        MessageInfo info = new HttpMessageInfo(request, response);
        assertSame(request, info.getRequestMessage());
        assertSame(response, info.getResponseMessage());
        var state = info.getMap();
        state.put("example.trace", 42);
        var nextRequest = new HttpServletRequestWrapper(request);
        var nextResponse = new HttpServletResponseWrapper(response);
        info.setRequestMessage(nextRequest);
        info.setResponseMessage(nextResponse);
        assertSame(nextRequest, info.getRequestMessage());
        assertSame(nextResponse, info.getResponseMessage());
        assertEquals(42, info.getMap().get("example.trace"));
        var provider = new Provider("HttpServlet", "shop");
        var config = provider.getServerAuthConfig("HttpServlet", "shop", null);
        var server = InvocationEvidence.observed(ServerAuthContext.class,
                config.getAuthContext(config.getAuthContextID(info), null, Map.of()));
        assertSame(AuthStatus.SUCCESS, server.validateRequest(info, new Subject(), null));
        state.remove("example.trace");
        assertSame(AuthStatus.FAILURE, server.validateRequest(info, new Subject(), null));
        assertEquals("AuthStatus.SEND_SUCCESS", AuthStatus.SEND_SUCCESS.toString());
        assertEquals("AuthStatus.SEND_FAILURE", AuthStatus.SEND_FAILURE.toString());
    }

    @Test void callerCallbackPassesThePrincipalObjectAndDoesNotMutateTheSubject() {
        Subject subject = new Subject();
        Principal principal = () -> "reader";
        var callback = new CallerPrincipalCallback(subject, principal);
        assertSame(principal, callback.getPrincipal());
        assertNull(callback.getName());
        assertSame(subject, callback.getSubject());
        assertTrue(subject.getPrincipals().isEmpty());
    }

    static class Module implements ClientAuthModule, ClientAuthContext {
        final int generation;
        Module(int generation) { this.generation = generation; }
        public void initialize(MessagePolicy request, MessagePolicy response, CallbackHandler handler,
                               Map<String, Object> properties) {}
        public Class<?>[] getSupportedMessageTypes() {
            return new Class<?>[]{HttpServletRequest.class, HttpServletResponse.class};
        }
        public AuthStatus secureRequest(MessageInfo info, Subject client) {
            info.getMap().put("example.generation", generation);
            return AuthStatus.SUCCESS;
        }
    }

    static class Settings implements ClientAuthConfig {
        int generation;
        final String layer;
        final String context;
        Settings(String layer, String context) { this.layer = layer; this.context = context; }
        public String getMessageLayer() { return layer; }
        public String getAppContext() { return context; }
        public String getAuthContextID(MessageInfo info) { return context; }
        public boolean isProtected() { return true; }
        public void refresh() { generation++; }
        public ClientAuthContext getAuthContext(String id, Subject subject, Map<String, Object> properties) {
            return context.equals(id) ? new Module(generation) : null;
        }
    }

    static class Provider implements AuthConfigProvider {
        final Settings settings;
        Provider(String layer, String app) { settings = new Settings(layer, app); }
        public ClientAuthConfig getClientAuthConfig(String layer, String context, CallbackHandler handler) {
            return layer.equals(settings.layer) && context.equals(settings.context) ? settings : null;
        }
        public ServerAuthConfig getServerAuthConfig(String layer, String context, CallbackHandler handler) {
            return new ServerAuthConfig() {
                public String getMessageLayer() { return layer; }
                public String getAppContext() { return context; }
                public String getAuthContextID(MessageInfo info) { return context; }
                public void refresh() { settings.refresh(); }
                public boolean isProtected() { return true; }
                public ServerAuthContext getAuthContext(String key, Subject service, Map<String, Object> properties) {
                    return (exchange, caller, server) -> exchange.getMap().containsKey("example.trace")
                            ? AuthStatus.SUCCESS : AuthStatus.FAILURE;
                }
            };
        }
        public void refresh() { settings.refresh(); }
    }

    // Keep registrations test-local. The global factory may persist registrations to disk.
    static class Registry extends AuthConfigFactory {
        record Key(String layer, String context) {
            String id() { return layer + "/" + context; }
        }
        final Map<Key, AuthConfigProvider> providers = new HashMap<>();
        Registry() { super(); }
        public String registerConfigProvider(String name, Map<String, String> properties, String layer,
                                             String app, String description) {
            if (!Provider.class.getName().equals(name)) throw new IllegalArgumentException(name);
            return registerConfigProvider(new Provider(layer, app), layer, app, description);
        }
        public String registerConfigProvider(AuthConfigProvider provider, String layer, String app, String description) {
            var key = new Key(layer, app);
            providers.put(key, provider);
            return key.id();
        }
        public AuthConfigProvider getConfigProvider(String layer, String context, RegistrationListener listener) {
            return providers.get(new Key(layer, context));
        }
        public String registerServerAuthModule(ServerAuthModule module, Object ctx) { throw new UnsupportedOperationException(); }
        public void removeServerAuthModule(Object ctx) { throw new UnsupportedOperationException(); }
        public boolean removeRegistration(String id) { return providers.keySet().removeIf(key -> key.id().equals(id)); }
        public String[] detachListener(RegistrationListener listener, String layer, String app) { return new String[0]; }
        public String[] getRegistrationIDs(AuthConfigProvider provider) {
            return providers.entrySet().stream().filter(e -> e.getValue() == provider || provider == null)
                    .map(e -> e.getKey().id()).toArray(String[]::new);
        }
        public RegistrationContext getRegistrationContext(String id) { throw new UnsupportedOperationException(); }
        public void refresh() { providers.values().forEach(AuthConfigProvider::refresh); }
    }

    @Test void refreshChangesNewContextsWithoutChangingInflightExchanges() throws Exception {
        AuthConfigFactory factory = new Registry();
        String id = factory.registerConfigProvider(Provider.class.getName(), Map.of(), "HttpServlet", "shop", "test");
        var provider = factory.getConfigProvider("HttpServlet", "shop", null);
        assertNull(provider.getClientAuthConfig("HttpServlet", "other", null));
        var config = InvocationEvidence.observed(ClientAuthConfig.class,
                provider.getClientAuthConfig("HttpServlet", "shop", null));
        AuthConfig base = config;
        assertEquals("HttpServlet", base.getMessageLayer());
        var info = new HttpMessageInfo(message(HttpServletRequest.class), message(HttpServletResponse.class));
        var subject = new Subject();
        String key = base.getAuthContextID(info);
        var first = InvocationEvidence.observed(ClientAuthContext.class, config.getAuthContext(key, subject, Map.of()));
        ClientAuthModule module = (ClientAuthModule) first;
        assertArrayEquals(new Class<?>[]{HttpServletRequest.class, HttpServletResponse.class},
                module.getSupportedMessageTypes());
        base.refresh();
        provider.refresh();
        factory.refresh();
        var next = config.getAuthContext(key, subject, Map.of());
        assertSame(AuthStatus.SUCCESS, first.secureRequest(info, subject));
        assertEquals(0, info.getMap().get("example.generation"));
        assertSame(AuthStatus.SUCCESS, next.secureRequest(info, subject));
        assertEquals(3, info.getMap().get("example.generation"));
        assertTrue(factory.removeRegistration(id));
        assertNull(factory.getConfigProvider("HttpServlet", "shop", null));
    }
}
