// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.management.*;
import javax.management.openmbean.*;
import javax.management.remote.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class JmxEmitterTest {
    @MXBean public interface Meter { Integer getReading(); }

    public static class Gauge extends StandardEmitterMBean implements Meter {
        Gauge(NotificationEmitter emitter) { super(Meter.class, emitter); }
        Gauge(boolean mapped, NotificationEmitter emitter) { super(Meter.class, mapped, emitter); }
        public Integer getReading() { return 5; }
    }

    private final MBeanServer beans = MBeanServerFactory.newMBeanServer();
    private final ObjectName name = new ObjectName("app:type=Meter");

    public JmxEmitterTest() throws Exception {}

    @Test void mappedAndStandardEmittersExposeTheSameReadingAndDifferentDescriptors() throws Exception {
        var marker = Meter.class.getAnnotation(MXBean.class);
        var source = new NotificationBroadcasterSupport();
        var mapped = new Gauge(marker.value(), source);
        var standard = new Gauge(source);
        assertEquals("true", mapped.getMBeanInfo().getDescriptor().getFieldValue("mxbean"));
        assertEquals("false", standard.getMBeanInfo().getDescriptor().getFieldValue("mxbean"));
        assertEquals(5, standard.getAttribute("Reading"));
        assertEquals(5, mapped.getAttribute("Reading"));
        var metadata = assertInstanceOf(OpenMBeanAttributeInfo.class, mapped.getMBeanInfo().getAttributes()[0]);
        OpenType<?> type = metadata.getOpenType();
        assertEquals(SimpleType.INTEGER, type);
        assertEquals(SimpleType.INTEGER.hashCode(), type.hashCode());
        assertThrows(IllegalArgumentException.class, () -> new Gauge(null));
    }

    @Test void namedListenerRemovalRequiresTheSameFilterAndHandback() throws Exception {
        var gauge = new Gauge(new NotificationBroadcasterSupport());
        var listener = new ObjectName("app:type=Sink");
        var sink = new LocalJmxConnectionTest.Sink();
        beans.registerMBean(gauge, name);
        beans.registerMBean(sink, listener);
        MBeanServerConnection view = beans;
        NotificationFilter filter = event -> event.getType().equals("value");
        Object tag = new Object();
        view.addNotificationListener(name, listener, filter, tag);
        NotificationListener publish = (n, context) -> gauge.sendNotification(n);
        publish.handleNotification(new Notification("other", gauge, 1), null);
        assertEquals(0, sink.getCount());
        assertThrows(ListenerNotFoundException.class,
                () -> beans.removeNotificationListener(name, listener, filter, new Object()));
        publish.handleNotification(new Notification("value", gauge, 2), null);
        assertEquals(1, sink.getCount());
        beans.removeNotificationListener(name, listener, filter, tag);
        publish.handleNotification(new Notification("value", gauge, 3), null);
        assertEquals(1, sink.getCount());
    }

    @Test @SuppressWarnings("deprecation")
    void attributeLookupUsesQueryContextAndIgnoresLegacySetters() throws Exception {
        beans.registerMBean(new Gauge(new NotificationBroadcasterSupport()), name);
        class Reading extends AttributeValueExp {
            Reading() { super("Reading"); }
            Object read(ObjectName target) { return super.getAttribute(target); }
        }
        var context = new QueryEval() {};
        var previous = QueryEval.getMBeanServer();
        try {
            context.setMBeanServer(beans);
            var reading = new Reading();
            reading.setMBeanServer(null);
            name.setMBeanServer(null);
            var literal = new StringValueExp();
            literal.setMBeanServer(null);
            assertSame(literal, literal.apply(name));
            assertNull(literal.getValue());
            assertEquals(5, reading.read(name));
            assertNull(reading.read(new ObjectName("app:type=Absent")));
            var empty = new AttributeValueExp();
            assertThrows(BadAttributeValueExpException.class, () -> empty.apply(name));
        } finally {
            context.setMBeanServer(previous);
        }
    }

    @Test void operationMetadataDistinguishesOverloadsWhenUsedAsMapKeys() {
        var operation = new MBeanOperationInfo("reset", "reset meter", null, "void", MBeanOperationInfo.ACTION);
        var copy = (MBeanOperationInfo) operation.clone();
        var overload = new MBeanOperationInfo("reset", "reset meter",
                new MBeanParameterInfo[]{new MBeanParameterInfo("value", "int", "initial")},
                "void", MBeanOperationInfo.ACTION);
        assertTrue(operation.equals(copy));
        assertFalse(operation.equals(overload));
        assertEquals(operation.hashCode(), copy.hashCode());
        MBeanFeatureInfo key = copy;
        assertEquals(operation.hashCode(), key.hashCode());
        assertTrue(overload.toString().contains("initial"));
        assertEquals("no argument", Map.of(operation, "no argument", overload, "with value").get(copy));
    }

    @Test void principalLookupAndRemoteErrorWrappingPreserveIdentity() {
        var first = new JMXPrincipal("operator");
        var other = new JMXPrincipal(first.getName());
        assertTrue(first.equals(other));
        assertEquals(first.hashCode(), other.hashCode());
        assertTrue(first.toString().contains("operator"));
        assertFalse(first.equals(new JMXPrincipal("reader")));
        var error = new AssertionError("failed");
        assertSame(error, new RuntimeErrorException(error).getCause());
        assertSame(error, new JMXServerErrorException("call failed", error).getCause());
    }
}
