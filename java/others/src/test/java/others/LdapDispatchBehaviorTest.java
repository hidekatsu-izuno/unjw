// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.reflect.Proxy;
import java.net.URI;
import java.util.*;
import javax.naming.*;
import javax.naming.ldap.*;
import javax.naming.ldap.spi.*;
import javax.naming.spi.InitialContextFactory;
import java.io.IOException;
import javax.net.ssl.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class LdapDispatchBehaviorTest {
    // Keep the controls local to each context and let the JDK build the extended response.
    static class State {
        Control[] connection, requests, responses;
        static Control[] copy(Control[] controls) { return controls == null ? null : controls.clone(); }
        LdapContext context() {
            return (LdapContext) Proxy.newProxyInstance(getClass().getClassLoader(),
                    new Class<?>[]{LdapContext.class}, (proxy, method, args) -> {
                        switch (method.getName()) {
                            case "getConnectControls": return copy(connection);
                            case "reconnect": connection = copy((Control[]) args[0]); return null;
                            case "getRequestControls": return copy(requests);
                            case "setRequestControls": requests = copy((Control[]) args[0]); return null;
                            case "getResponseControls": return copy(responses);
                            case "newInstance":
                                var state = new State();
                                state.connection = copy(connection);
                                state.requests = copy((Control[]) args[0]);
                                return state.context();
                            case "extendedOperation":
                                var request = (ExtendedRequest) args[0];
                                responses = new Control[]{new BasicControl(request.getID())};
                                return request.createExtendedResponse(request.getID(), null, 0, 0);
                            case "close": return null;
                            default: throw new OperationNotSupportedException(method.getName());
                        }
                    });
        }
    }

    public static class Factory implements InitialContextFactory {
        public Context getInitialContext(Hashtable<?, ?> env) {
            var state = new State();
            state.connection = State.copy((Control[]) env.get("java.naming.ldap.control.connect"));
            return state.context();
        }
    }

    @Test void clonedContextIsolatesRequestControlsAndReconnectDoesNotMutateTheParent() throws Exception {
        var env = new Hashtable<String, Object>();
        env.put(Context.INITIAL_CONTEXT_FACTORY, Factory.class.getName());
        Control first = new BasicControl("1.2.3");
        Control next = new BasicControl("1.2.4");
        Control[] initial = {first};
        LdapContext root = new InitialLdapContext(env, initial);
        try {
            initial[0] = next;
            assertArrayEquals(new Control[]{first}, root.getConnectControls());
            root.setRequestControls(initial);
            var child = root.newInstance(new Control[]{first});
            try {
                child.reconnect(new Control[]{next});
                assertArrayEquals(new Control[]{first}, root.getConnectControls());
                assertArrayEquals(new Control[]{next}, child.getConnectControls());
                assertArrayEquals(new Control[]{next}, root.getRequestControls());
                assertArrayEquals(new Control[]{first}, child.getRequestControls());
                assertNull(root.getResponseControls());
                var response = assertInstanceOf(StartTlsResponse.class, root.extendedOperation(new StartTlsRequest()));
                assertEquals(StartTlsRequest.OID, root.getResponseControls()[0].getID());
                assertNull(child.getResponseControls());
                response.close();
            } finally {
                child.close();
            }
        } finally {
            root.close();
        }
    }

    static class ManagedResponse extends StartTlsResponse {
        private final StartTlsResponse delegate;
        private boolean closed;
        ManagedResponse(StartTlsResponse delegate) { super(); this.delegate = delegate; }
        public void setEnabledCipherSuites(String[] suites) { delegate.setEnabledCipherSuites(suites); }
        public void setHostnameVerifier(HostnameVerifier verifier) { delegate.setHostnameVerifier(verifier); }
        public SSLSession negotiate() throws IOException {
            if (closed) throw new IOException("closed");
            return delegate.negotiate();
        }
        public SSLSession negotiate(SSLSocketFactory factory) throws IOException {
            if (closed) throw new IOException("closed");
            return delegate.negotiate(factory);
        }
        public void close() throws IOException {
            if (!closed) delegate.close();
            closed = true;
        }
    }

    @Test void tlsResponseRejectsNegotiationWithoutAnUnderlyingConnection() throws Exception {
        var previous = System.setProperty(Context.INITIAL_CONTEXT_FACTORY, Factory.class.getName());
        try {
            var root = new InitialLdapContext();
            try {
                StartTlsResponse result = new ManagedResponse(assertInstanceOf(StartTlsResponse.class,
                        root.extendedOperation(new StartTlsRequest())));
                var factory = (SSLSocketFactory) SSLSocketFactory.getDefault();
                result.setEnabledCipherSuites(factory.getDefaultCipherSuites());
                result.setHostnameVerifier((hostname, session) -> fail("No connection should be negotiated"));
                assertThrows(IllegalStateException.class, result::negotiate);
                assertThrows(IllegalStateException.class, () -> result.negotiate(factory));
                result.close();
                assertEquals("closed", assertThrows(IOException.class, result::negotiate).getMessage());
            } finally {
                root.close();
            }
        } finally {
            if (previous == null) System.clearProperty(Context.INITIAL_CONTEXT_FACTORY);
            else System.setProperty(Context.INITIAL_CONTEXT_FACTORY, previous);
        }
    }

    public static class Decode extends ControlFactory {
        public Decode() { super(); }
        public Control getControlInstance(Control input) {
            return input.getID().equals("1.2.3") ? new BasicControl("1.2.4", true, input.getEncodedValue()) : null;
        }
    }

    @Test void factoryChainTransformsOnlyTheRecognizedControl() throws Exception {
        var env = new Hashtable<String, String>();
        env.put(LdapContext.CONTROL_FACTORIES, Decode.class.getName());
        var source = new BasicControl("1.2.3", false, new byte[]{42});
        ControlFactory factory = new Decode();
        var decoded = factory.getControlInstance(source);
        var result = ControlFactory.getControlInstance(source, null, env);
        assertEquals("1.2.4", result.getID());
        assertArrayEquals(decoded.getEncodedValue(), result.getEncodedValue());
        assertTrue(result.isCritical());
        assertNull(factory.getControlInstance(result));
        assertSame(result, ControlFactory.getControlInstance(result, null, env));
    }

    @Test void endpointProviderPreservesTheBaseNameWhenSelectingALocalReplica() throws Exception {
        class Replica extends LdapDnsProvider {
            Replica() { super(); }
            public Optional<LdapDnsProviderResult> lookupEndpoints(String url, Map<?, ?> env) {
                var address = URI.create(url);
                if (!"example.test".equals(address.getHost())) return Optional.empty();
                return Optional.of(new LdapDnsProviderResult(address.getHost(),
                        List.of("ldap://" + env.get("replica") + address.getRawPath())));
            }
        }
        LdapDnsProvider provider = new Replica();
        var result = provider.lookupEndpoints("ldap://example.test/ou=west%20side", Map.of("replica", "localhost"))
                .orElseThrow();
        assertEquals("example.test", result.getDomainName());
        assertEquals(List.of("ldap://localhost/ou=west%20side"), result.getEndpoints());
        assertThrows(UnsupportedOperationException.class, () -> result.getEndpoints().clear());
        assertTrue(provider.lookupEndpoints("ldap://other.test", Map.of()).isEmpty());
    }
}
