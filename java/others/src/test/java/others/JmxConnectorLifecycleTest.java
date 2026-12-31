// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.lang.reflect.*;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.rmi.server.*;
import java.util.*;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.atomic.AtomicReference;
import javax.management.*;
import javax.management.remote.*;
import javax.management.remote.rmi.*;
import javax.security.auth.Subject;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class JmxConnectorLifecycleTest {
    private final MBeanServer beans = MBeanServerFactory.newMBeanServer("demo");
    private final JMXServiceURL url = new JMXServiceURL("rmi", "127.0.0.1", 0);

    JmxConnectorLifecycleTest() throws IOException {}

    // Pin both ends to loopback even if the host's default RMI address is not local.
    private enum Local implements RMIClientSocketFactory, RMIServerSocketFactory {
        INSTANCE;
        public Socket createSocket(String host, int port) throws IOException {
            return new Socket(InetAddress.getLoopbackAddress(), port);
        }
        public ServerSocket createServerSocket(int port) throws IOException {
            return new ServerSocket(port, 0, InetAddress.getLoopbackAddress());
        }
    }

    static class Transport extends RMIJRMPServerImpl {
        final List<String> events = new CopyOnWriteArrayList<>();
        Transport() throws IOException { super(0, Local.INSTANCE, Local.INSTANCE, Map.of()); }
        protected void export() throws IOException {
            InvocationEvidence.callback();
            super.export();
            events.add("export");
        }
        protected String getProtocol() {
            InvocationEvidence.callback();
            return super.getProtocol();
        }
        protected RMIConnection makeClient(String id, Subject subject) throws IOException {
            InvocationEvidence.callback();
            var client = super.makeClient(id, subject);
            events.add("client");
            return client;
        }
        protected void clientClosed(RMIConnection client) throws IOException {
            super.clientClosed(client);
            events.add("released");
        }
        protected void closeClient(RMIConnection client) throws IOException {
            InvocationEvidence.callback();
            super.closeClient(client);
            events.add("close client");
        }
        protected void closeServer() throws IOException {
            InvocationEvidence.callback();
            super.closeServer();
            events.add("stop");
        }
    }

    @Test void serverStubExportsClientAndClosingClientReleasesIt() throws Exception {
        var transport = new Transport();
        var server = new RMIConnectorServer(url, Map.of(), transport, beans);
        server.start();
        try {
            RMIServerImpl endpoint = transport;
            var stub = assertInstanceOf(RMIServerImpl_Stub.class, endpoint.toStub());
            try (var client = stub.newClient(null)) {
                assertEquals("demo", client.getDefaultDomain(null));
                assertTrue(client.getConnectionId().startsWith("rmi:"));
                assertArrayEquals(new String[]{client.getConnectionId()}, server.getConnectionIds());
            }
            assertEquals(0, server.getConnectionIds().length);
        } finally {
            server.stop();
        }
        assertEquals(List.of("export", "client", "close client", "released", "stop"), transport.events);
    }

    private MBeanServerForwarder forwarding(List<String> calls) {
        var target = new AtomicReference<MBeanServer>();
        return (MBeanServerForwarder) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[]{MBeanServerForwarder.class}, (proxy, method, args) -> {
                    if (method.getName().equals("setMBeanServer")) {
                        target.set((MBeanServer) args[0]);
                        return null;
                    }
                    if (method.getName().equals("getMBeanServer")) return target.get();
                    calls.add(method.getName());
                    try {
                        return method.invoke(target.get(), args);
                    } catch (InvocationTargetException ex) {
                        throw ex.getCause();
                    }
                });
    }

    @Test void forwardingAndListenerRemovalApplyToLiveConnector() throws Exception {
        var environment = Map.of("test.label", "loopback",
                RMIConnectorServer.RMI_CLIENT_SOCKET_FACTORY_ATTRIBUTE, Local.INSTANCE,
                RMIConnectorServer.RMI_SERVER_SOCKET_FACTORY_ATTRIBUTE, Local.INSTANCE);
        JMXConnectorServerProvider provider = (address, env, server) -> new RMIConnectorServer(address, env, server);
        JMXConnectorServerMBean lifecycle = provider.newJMXConnectorServer(url, environment, beans);
        var calls = new CopyOnWriteArrayList<String>();
        var inner = forwarding(calls);
        inner.setMBeanServer(beans);
        var outer = forwarding(calls);
        lifecycle.setMBeanServerForwarder(inner);
        lifecycle.setMBeanServerForwarder(outer);
        assertSame(inner, outer.getMBeanServer());
        assertSame(beans, inner.getMBeanServer());
        assertThrows(IllegalStateException.class, () -> lifecycle.toJMXConnector(Map.of()));
        lifecycle.start();
        try {
            assertTrue(lifecycle.isActive());
            assertEquals("loopback", lifecycle.getAttributes().get("test.label"));
            assertFalse(lifecycle.getAttributes().containsKey(RMIConnectorServer.RMI_CLIENT_SOCKET_FACTORY_ATTRIBUTE));
            assertFalse(lifecycle.getAttributes().containsKey(RMIConnectorServer.RMI_SERVER_SOCKET_FACTORY_ATTRIBUTE));
            var seen = new CopyOnWriteArrayList<String>();
            NotificationListener listener = (event, tag) -> seen.add(tag + ":" + event.getType());
            try (var client = assertInstanceOf(RMIConnector.class, lifecycle.toJMXConnector(Map.of()))) {
                client.addConnectionNotificationListener(listener, null, "first");
                client.addConnectionNotificationListener(listener, null, "second");
                client.removeConnectionNotificationListener(listener, null, "first");
                client.connect();
                assertEquals("demo", client.getMBeanServerConnection().getDefaultDomain());
                assertTrue(calls.contains("getDefaultDomain"));
                assertArrayEquals(new String[]{client.getConnectionId()}, lifecycle.getConnectionIds());
                client.removeConnectionNotificationListener(listener);
            }
            assertEquals(List.of("second:" + JMXConnectionNotification.OPENED), seen);
            assertEquals(0, lifecycle.getConnectionIds().length);
        } finally {
            lifecycle.stop();
        }
        assertFalse(lifecycle.isActive());
    }

    @Test void deregistrationStopsServerAttachedDuringRegistration() throws Exception {
        class Endpoint extends JMXConnectorServer {
            boolean active;
            Endpoint() { super(); }
            public JMXServiceURL getAddress() { return url; }
            public Map<String, ?> getAttributes() { return Map.of(); }
            public boolean isActive() { return active; }
            public void start() { active = true; }
            public void stop() { active = false; }
        }
        JMXConnectorServer server = new Endpoint();
        var id = new ObjectName("demo:type=Connector");
        assertThrows(IllegalStateException.class, () -> server.toJMXConnector(Map.of()));
        assertEquals(id, server.preRegister(beans, id));
        server.postRegister(true);
        assertSame(beans, server.getMBeanServer());
        server.start();
        assertTrue(server.isActive());
        assertEquals(0, server.getConnectionIds().length);
        var supported = List.of(server.getNotificationInfo()[0].getNotifTypes());
        assertTrue(supported.containsAll(List.of(JMXConnectionNotification.OPENED,
                JMXConnectionNotification.CLOSED, JMXConnectionNotification.FAILED)));
        server.preDeregister();
        server.postDeregister();
        assertFalse(server.isActive());
    }

    @Test void failureAndClosureRemoveOnlyTheAffectedConnection() throws Exception {
        class Endpoint extends RMIConnectorServer {
            Endpoint() throws IOException { super(url, Map.of(), beans); }
            void open(String id) { super.connectionOpened(id, "open", null); }
            void close(String id) { super.connectionClosed(id, "closed", null); }
            void fail(String id) { super.connectionFailed(id, "failed", null); }
        }
        var endpoint = new Endpoint();
        var events = new ArrayList<String>();
        endpoint.addNotificationListener((n, h) -> events.add(n.getType()), null, null);
        endpoint.open("one");
        endpoint.open("two");
        endpoint.fail("two");
        assertArrayEquals(new String[]{"one"}, endpoint.getConnectionIds());
        endpoint.close("one");
        assertEquals(0, endpoint.getConnectionIds().length);
        assertEquals(List.of(JMXConnectionNotification.OPENED, JMXConnectionNotification.OPENED,
                JMXConnectionNotification.FAILED, JMXConnectionNotification.CLOSED), events);
    }
}
