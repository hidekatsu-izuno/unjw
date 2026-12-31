// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.IOException;
import java.lang.reflect.*;
import java.rmi.MarshalledObject;
import java.rmi.server.RemoteRef;
import java.util.*;
import javax.management.*;
import javax.management.remote.rmi.*;
import org.junit.jupiter.api.*;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class LocalJmxConnectionTest {
    private final MBeanServer beans = MBeanServerFactory.newMBeanServer("local");
    private final ObjectName name = new ObjectName("local:type=Counter");
    private final String type = ManagedObjectTest.Counter.class.getName();
    private final String[] signature = {"int"};
    private final MarshalledObject<Object[]> args = new MarshalledObject<>(new Object[]{7});
    private final RMIServerImpl server;
    private final RMIConnectionImpl connection;
    private final RMIConnectionImpl_Stub stub;
    private int closures;

    LocalJmxConnectionTest() throws Exception {
        // No objects are exported, so closing requires no RMI transport cleanup.
        server = new RMIJRMPServerImpl(0, null, null, Map.of()) {
            @Override protected void closeServer() {}
            @Override protected void clientClosed(RMIConnection client) {
                closures++;
            }
        };
        server.setMBeanServer(beans);
        var loader = getClass().getClassLoader();
        connection = new RMIConnectionImpl(server, "test-1", loader, null, Map.of());
        // Replace only transport. The JDK stub dispatches to the real JMX implementation.
        RemoteRef local = (RemoteRef) Proxy.newProxyInstance(loader, new Class<?>[]{RemoteRef.class},
                (proxy, method, params) -> {
                    if (!method.getName().equals("invoke")) throw new AssertionError(method);
                    try {
                        return ((Method) params[1]).invoke(connection, (Object[]) params[2]);
                    } catch (InvocationTargetException e) {
                        throw e.getCause();
                    }
                });
        stub = new RMIConnectionImpl_Stub(local);
    }

    @AfterEach void close() throws IOException {
        try {
            connection.close();
        } finally {
            server.close();
        }
        assertEquals(1, closures);
    }

    @Test void closingStubAndReleasingReferenceOnlyCloseOnce() throws Exception {
        assertEquals("test-1", connection.getConnectionId());
        assertEquals("test-1", stub.getConnectionId());
        assertTrue(connection.toString().contains("test-1"));
        stub.close();
        connection.unreferenced();
        assertEquals(1, closures);
    }

    @Test void registrationAndQueriesReflectServerState() throws Exception {
        int before = connection.getMBeanCount(null);
        var registered = stub.createMBean(type, name, null);
        assertEquals(before + 1, stub.getMBeanCount(null));
        assertTrue(connection.isRegistered(name, null));
        assertEquals(registered, connection.getObjectInstance(name, null));
        assertEquals(Set.of(registered), stub.queryMBeans(name, null, null));
        assertEquals(Set.of(name), connection.queryNames(name, null, null));
        assertTrue(stub.isInstanceOf(name, type, null));
        assertEquals(type, connection.getMBeanInfo(name, null).getClassName());
        assertEquals("local", stub.getDefaultDomain(null));
        assertTrue(List.of(connection.getDomains(null)).contains("local"));
        assertTrue(List.of(stub.getDomains(null)).contains("local"));
        assertThrows(InstanceAlreadyExistsException.class, () -> connection.createMBean(type, name, null));
        stub.unregisterMBean(name, null);
        assertFalse(stub.isRegistered(name, null));
        assertEquals(Set.of(), stub.queryNames(name, null, null));
        assertThrows(InstanceNotFoundException.class, () -> stub.getObjectInstance(name, null));
    }

    @Test void constructorAndOperationArgumentsAreUnmarshalled() throws Exception {
        connection.createMBean(type, name, args, signature, null);
        assertEquals(7, stub.getAttribute(name, "Value", null));
        assertEquals(14, connection.invoke(name, "add", args, signature, null));
        assertEquals(21, stub.invoke(name, "add", args, signature, null));
        assertEquals(21, connection.getAttribute(name, "Value", null));
        assertEquals(type, stub.getMBeanInfo(name, null).getClassName());
        assertTrue(connection.isInstanceOf(name, type, null));
        assertEquals(Set.of(new ObjectInstance(name, type)), connection.queryMBeans(name, null, null));
    }

    @Test void bulkOperationsOmitUnknownAttributes() throws Exception {
        stub.createMBean(type, name, args, signature, null);
        connection.setAttribute(name, new MarshalledObject<>(new Attribute("Value", 4)), null);
        String[] requested = {"Missing", "Value"};
        assertEquals(List.of(new Attribute("Value", 4)), stub.getAttributes(name, requested, null));
        var values = new AttributeList();
        values.add(new Attribute("Missing", 11));
        values.add(new Attribute("Value", 12));
        var updates = new MarshalledObject<>(values);
        var expected = List.of(new Attribute("Value", 12));
        assertEquals(expected, connection.setAttributes(name, updates, null));
        stub.setAttribute(name, new MarshalledObject<>(new Attribute("Value", 13)), null);
        assertEquals(13, connection.getAttribute(name, "Value", null));
        assertEquals(expected, stub.setAttributes(name, updates, null));
        assertEquals(expected, connection.getAttributes(name, requested, null));
        assertThrows(AttributeNotFoundException.class, () -> stub.getAttribute(name, "Missing", null));
    }

    @Test void absentClassLoaderPreventsRegistration() throws Exception {
        var missing = new ObjectName("local:type=Loader");
        assertThrows(InstanceNotFoundException.class, () -> stub.createMBean(type, name, missing, null));
        assertThrows(InstanceNotFoundException.class, () -> connection.createMBean(type, name, missing, null));
        assertThrows(InstanceNotFoundException.class,
                () -> stub.createMBean(type, name, missing, args, signature, null));
        assertThrows(InstanceNotFoundException.class,
                () -> connection.createMBean(type, name, missing, args, signature, null));
        assertFalse(beans.isRegistered(name));
    }

    public interface SinkMBean { int getCount(); }

    public static class Sink implements SinkMBean, NotificationListener {
        private int count;
        public int getCount() { return count; }
        public void handleNotification(Notification n, Object context) { count++; }
    }

    @Test void namedListenerStopsReceivingRegistrationEventsAfterRemoval() throws Exception {
        var listener = new ObjectName("local:type=Sink");
        var sink = new Sink();
        beans.registerMBean(sink, listener);
        var delegate = MBeanServerDelegate.DELEGATE_NAME;
        stub.addNotificationListener(delegate, listener, null, null, null);
        connection.createMBean(type, name, null);
        assertEquals(1, sink.getCount());
        connection.removeNotificationListener(delegate, listener, null, null, null);
        stub.unregisterMBean(name, null);
        assertEquals(1, sink.getCount());
        connection.addNotificationListener(delegate, listener, null, null, null);
        stub.createMBean(type, name, null);
        assertEquals(2, sink.getCount());
        stub.removeNotificationListener(delegate, listener, null);
        assertThrows(ListenerNotFoundException.class,
                () -> connection.removeNotificationListener(delegate, listener, null));
        assertThrows(ListenerNotFoundException.class,
                () -> stub.removeNotificationListener(delegate, listener, null, null, null));
    }

    @Test void remoteInterfaceUpdatesAreVisibleToFilteredQueries() throws Exception {
        RMIConnection client = stub;
        var instance = client.createMBean(type, name, null);
        assertEquals(instance, client.getObjectInstance(name, null));
        assertEquals(type, client.getMBeanInfo(name, null).getClassName());
        assertTrue(client.isInstanceOf(name, type, null));
        var query = new MarshalledObject<>(Query.gt(Query.attr("Value"), Query.value(10)));
        assertTrue(client.queryMBeans(name, query, null).isEmpty());
        client.setAttribute(name, new MarshalledObject<>(new Attribute("Value", 4)), null);
        assertEquals(11, client.invoke(name, "add", args, signature, null));
        assertEquals(Set.of(instance), client.queryMBeans(name, query, null));
        var reset = new AttributeList();
        reset.add(new Attribute("Value", 0));
        assertEquals(reset, client.setAttributes(name, new MarshalledObject<>(reset), null));
        assertEquals(reset, client.getAttributes(name, new String[]{"Value"}, null));
        assertTrue(client.queryMBeans(name, query, null).isEmpty());
    }

    @Test void exactRemovalPreservesOtherSubscriptionsForTheSameListener() throws Exception {
        var listener = new ObjectName("local:type=Sink");
        var sink = new Sink();
        beans.registerMBean(sink, listener);
        var delegate = MBeanServerDelegate.DELEGATE_NAME;
        RMIConnection client = stub;
        client.addNotificationListener(delegate, listener, null, null, null);
        client.addNotificationListener(delegate, listener, null, new MarshalledObject<>("tag"), null);
        client.createMBean(type, name, null);
        assertEquals(2, sink.getCount());
        client.removeNotificationListener(delegate, listener, null, null, null);
        client.unregisterMBean(name, null);
        assertEquals(3, sink.getCount());
        client.removeNotificationListener(delegate, listener, null);
        client.createMBean(type, name, null);
        assertEquals(3, sink.getCount());
    }

    @Test void bufferedNotificationsCarryOnlyActiveListenerIds() throws Exception {
        var delegate = MBeanServerDelegate.DELEGATE_NAME;
        var names = new ObjectName[]{delegate};
        var filters = new MarshalledObject<?>[]{null};
        var original = connection.addNotificationListeners(names, filters, null);
        var added = stub.addNotificationListeners(names, filters, null);
        assertNotEquals(original[0], added[0]);
        connection.removeNotificationListeners(delegate, original, null);
        long cursor = stub.fetchNotifications(-1, 10, 0).getNextSequenceNumber();
        stub.createMBean(type, name, null);
        var result = stub.fetchNotifications(cursor, 10, 1000);
        var batch = result.getTargetedNotifications();
        assertEquals(1, batch.length);
        assertEquals(added[0], batch[0].getListenerID());
        var registration = assertInstanceOf(MBeanServerNotification.class, batch[0].getNotification());
        assertEquals(name, registration.getMBeanName());
        assertTrue(batch[0].toString().contains(registration.toString()));
        assertTrue(result.toString().contains("nnotifs=1"));
        stub.removeNotificationListeners(delegate, added, null);
        stub.unregisterMBean(name, null);
        assertEquals(0, stub.fetchNotifications(result.getNextSequenceNumber(), 10, 0)
                .getTargetedNotifications().length);
    }
}
