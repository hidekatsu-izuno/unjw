// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.management.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class ManagementDispatchTest {
    public interface ItemMBean {
        String getLabel();
        float getPrice();
    }

    public static class Item implements ItemMBean {
        private final String label;
        private final float price;
        public Item(String label, float price) {
            this.label = label;
            this.price = price;
        }
        public String getLabel() { return label; }
        public float getPrice() { return price; }
    }

    private final MBeanServer server = MBeanServerFactory.newMBeanServer();
    private final ObjectName name = new ObjectName("catalog", "id", "a");
    private final String type = Item.class.getName();
    private final Object[] arguments = {"apple", 1.25f};
    private final String[] signature = {"java.lang.String", "float"};

    public ManagementDispatchTest() throws Exception {}

    @Test void matchingUsesAttributeValuesAndRestoresTheQueryContext() throws Exception {
        var first = server.createMBean(type, name, arguments, signature);
        var second = new ObjectName("catalog", new Hashtable<>(Map.of("id", "b")));
        MBeanServerConnection connection = server;
        connection.createMBean(type, second, new Object[]{"pear", 3.5f}, signature);
        var expected = new ObjectInstance("catalog:id=a", type);
        assertEquals(expected, first);
        assertEquals(first.hashCode(), expected.hashCode());
        assertTrue(first.toString().contains(name.toString()));
        var label = new AttributeValueExp("Label");
        assertEquals("Label", label.toString());
        var prefix = Query.initialSubString(label, Query.value("ap"));
        var suffix = Query.finalSubString(label, Query.value("le"));
        var price = Query.between(Query.attr("Price"), Query.value((Number) 1), Query.value(2.0f));
        QueryExp selected = Query.and(Query.and(prefix, suffix), price);
        assertEquals(Set.of(name), server.queryNames(new ObjectName("catalog:*"), selected));
        var previous = QueryEval.getMBeanServer();
        try {
            selected.setMBeanServer(server);
            assertTrue(selected.apply(name));
            assertFalse(selected.apply(second));
            ValueExp expression = Query.attr("Label");
            expression.setMBeanServer(server);
            var value = assertInstanceOf(StringValueExp.class, expression.apply(name));
            assertEquals("apple", value.getValue());
            assertSame(value, value.apply(second));
        } finally {
            selected.setMBeanServer(previous);
        }
        assertSame(previous, QueryEval.getMBeanServer());
    }

    @Test void missingLoaderPreventsBothCreationPaths() throws Exception {
        var missing = new ObjectName("catalog:id=missing");
        MBeanServerConnection connection = server;
        assertThrows(InstanceNotFoundException.class, () -> server.createMBean(type, name, missing));
        assertThrows(InstanceNotFoundException.class, () -> server.createMBean(type, name, missing, arguments, signature));
        assertThrows(InstanceNotFoundException.class, () -> connection.createMBean(type, name, missing));
        assertThrows(InstanceNotFoundException.class,
                () -> connection.createMBean(type, name, missing, arguments, signature));
        assertFalse(server.isRegistered(name));
    }

    @Test void standardAndMxBeanProxiesReadTheRegisteredAttributes() throws Throwable {
        server.registerMBean(new Item("apple", 1.25f), name);
        var proxy = JMX.newMBeanProxy(server, name, ItemMBean.class, false);
        assertEquals("apple", proxy.getLabel());
        assertFalse(proxy instanceof NotificationEmitter);
        var handler = new MBeanServerInvocationHandler(server, name);
        assertEquals(1.25f, handler.invoke(proxy, ItemMBean.class.getMethod("getPrice"), null));
        var second = new ObjectName("catalog:id=mx");
        server.registerMBean(new StandardMBean(new Item("pear", 3.5f), ItemMBean.class, true), second);
        var mx = JMX.newMXBeanProxy(server, second, ItemMBean.class);
        assertEquals("pear", mx.getLabel());
        assertEquals(3.5f, mx.getPrice());
    }

    @Test void immutableDescriptorRejectsChangesWithoutPartialUpdates() {
        var descriptor = new ImmutableDescriptor(Map.of("owner", "A", "cost", 2));
        descriptor.setField("OWNER", "A");
        descriptor.removeField("absent");
        assertThrows(RuntimeOperationsException.class, () -> descriptor.setField("owner", "B"));
        assertThrows(RuntimeOperationsException.class, () -> descriptor.removeField("cost"));
        assertThrows(RuntimeOperationsException.class, () -> descriptor.setFields(
                new String[]{"cost", "owner"}, new Object[]{3, "B"}));
        assertArrayEquals(new Object[]{2, "A"}, descriptor.getFieldValues("COST", "owner"));
    }

    @Test void emitterRemovesOnlySelectedRegistration() throws Exception {
        var queue = new ArrayDeque<Runnable>();
        var broadcaster = new NotificationBroadcasterSupport(queue::add);
        var emitter = new StandardEmitterMBean(new Item("apple", 1.25f), ItemMBean.class, false, broadcaster);
        var events = new ArrayList<String>();
        NotificationListener listener = (event, key) -> events.add(key + ":" + event.getSequenceNumber());
        NotificationFilter onlyUpdate = event -> "update".equals(event.getType());
        emitter.addNotificationListener(listener, onlyUpdate, "one");
        emitter.addNotificationListener(listener, null, "all");
        var update = new Notification("update", name, 7, "changed");
        assertTrue(update.toString().contains("changed"));
        emitter.sendNotification(update);
        assertEquals(2, queue.size());
        assertTrue(events.isEmpty());
        while (!queue.isEmpty()) queue.remove().run();
        assertEquals(List.of("one:7", "all:7"), events);
        emitter.removeNotificationListener(listener, onlyUpdate, "one");
        assertThrows(ListenerNotFoundException.class,
                () -> broadcaster.removeNotificationListener(listener, onlyUpdate, "one"));
        emitter.sendNotification(update);
        assertEquals(1, queue.size());
        queue.remove().run();
        assertEquals(List.of("one:7", "all:7", "all:7"), events);
        emitter.removeNotificationListener(listener);
        emitter.sendNotification(update);
        assertTrue(queue.isEmpty());
    }

    @Test void typedAttributeViewRejectsUnrelatedObjects() {
        var list = new AttributeList(2);
        list.add(new Attribute("Label", "a"));
        list.set(0, new Attribute("Label", "b"));
        var view = list.asList();
        var expected = new Attribute("Label", "b");
        assertEquals(expected, view.getFirst());
        assertEquals(expected.hashCode(), view.getFirst().hashCode());
        assertThrows(IllegalArgumentException.class, () -> list.add(0, (Object) "bad"));
        assertEquals(List.of(expected), view);
    }

    @Test void metadataCopiesAreIndependentOfReturnedArrays() throws Exception {
        server.registerMBean(new Item("apple", 1.25f), name);
        MBeanInfo info = server.getMBeanInfo(name);
        var copy = (MBeanInfo) info.clone();
        assertNotSame(info, copy);
        assertEquals(info, copy);
        assertEquals(info.hashCode(), copy.hashCode());
        assertTrue(copy.toString().contains(type));
        var attributes = copy.getAttributes();
        var first = attributes[0];
        attributes[0] = null;
        var cloned = (MBeanAttributeInfo) first.clone();
        assertNotSame(first, cloned);
        assertEquals(cloned, copy.getAttributes()[0]);
        assertEquals(first.hashCode(), cloned.hashCode());
        var ctor = info.getConstructors()[0];
        var duplicate = (MBeanConstructorInfo) ctor.clone();
        assertTrue(ctor.equals(duplicate));
        assertEquals(ctor.hashCode(), duplicate.hashCode());
        assertTrue(ctor.toString().contains(type));
        assertEquals(ctor.getSignature()[0].hashCode(), duplicate.getSignature()[0].hashCode());
        var notice = new MBeanNotificationInfo(new String[]{"update"}, Notification.class.getName(), "changed");
        var other = (MBeanNotificationInfo) notice.clone();
        assertTrue(notice.equals(other));
        assertEquals(notice.hashCode(), other.hashCode());
        assertTrue(notice.toString().contains("update"));
    }
}
