// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.concurrent.*;
import javax.management.*;
import javax.management.monitor.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class MonitorNotificationTest {
    public interface SensorMBean {
        String getLabel();
        int getBroken();
    }

    public static class Sensor implements SensorMBean {
        public String getLabel() { return "sensor"; }
        public int getBroken() { throw new IllegalStateException("not available"); }
    }

    @SuppressWarnings("deprecation")
    private static class Gauge extends GaugeMonitor {
        synchronized void checkInitialCapacity() {
            assertEquals(capacityIncrement, alreadyNotifieds.length);
        }
        synchronized void checkFlag(String notification) {
            int expected = switch (notification) {
                case MonitorNotification.OBSERVED_OBJECT_ERROR -> OBSERVED_OBJECT_ERROR_NOTIFIED;
                case MonitorNotification.OBSERVED_ATTRIBUTE_ERROR -> OBSERVED_ATTRIBUTE_ERROR_NOTIFIED;
                case MonitorNotification.OBSERVED_ATTRIBUTE_TYPE_ERROR -> OBSERVED_ATTRIBUTE_TYPE_ERROR_NOTIFIED;
                case MonitorNotification.RUNTIME_ERROR -> RUNTIME_ERROR_NOTIFIED;
                default -> throw new AssertionError(notification);
            };
            assertArrayEquals(new int[]{expected}, alreadyNotifieds);
            assertEquals(expected, alreadyNotified);
        }
        synchronized void checkReset() {
            assertEquals(RESET_FLAGS_ALREADY_NOTIFIED, alreadyNotified);
            assertArrayEquals(new int[]{RESET_FLAGS_ALREADY_NOTIFIED}, alreadyNotifieds);
        }
    }

    private void checkFailure(boolean registered, String attribute, String expected) throws Exception {
        var server = MBeanServerFactory.newMBeanServer();
        var sensor = new ObjectName("test:type=Sensor");
        if (registered) server.registerMBean(new Sensor(), sensor);
        var monitor = new Gauge();
        monitor.checkInitialCapacity();
        monitor.preRegister(server, new ObjectName("test:type=Monitor"));
        monitor.postRegister(true);
        var notifications = new LinkedBlockingQueue<MonitorNotification>();
        monitor.addNotificationListener((event, data) -> notifications.add((MonitorNotification) event), null, null);
        monitor.addObservedObject(sensor);
        monitor.setObservedAttribute(attribute);
        monitor.checkReset();
        monitor.setGranularityPeriod(10);
        try {
            monitor.start();
            var event = notifications.poll(5, TimeUnit.SECONDS);
            assertNotNull(event);
            assertEquals(sensor, event.getObservedObject());
            assertEquals(attribute, event.getObservedAttribute());
            assertEquals(expected, event.getType());
            monitor.checkFlag(expected);
        } finally {
            monitor.preDeregister();
            monitor.postDeregister();
        }
        assertFalse(monitor.isActive());
        monitor.removeObservedObject(sensor);
        monitor.addObservedObject(sensor);
        monitor.checkReset();
    }

    @Test void missingBeanIsReportedSeparatelyFromMissingAttribute() throws Exception {
        checkFailure(false, "Label", MonitorNotification.OBSERVED_OBJECT_ERROR);
        checkFailure(true, "Absent", MonitorNotification.OBSERVED_ATTRIBUTE_ERROR);
    }

    @Test void wrongGaugeTypeAndGetterExceptionsSetDifferentFlags() throws Exception {
        checkFailure(true, "Label", MonitorNotification.OBSERVED_ATTRIBUTE_TYPE_ERROR);
        checkFailure(true, "Broken", MonitorNotification.RUNTIME_ERROR);
    }

    @Test void deregistrationStopsTheMonitorEvenAfterFailedRegistration() throws Exception {
        class Manual extends Monitor {
            int stops;
            Manual() { super(); }
            public void start() {}
            public void stop() { stops++; }
        }
        var monitor = new Manual();
        monitor.postRegister(false);
        assertEquals(0, monitor.stops);
        monitor.preDeregister();
        assertEquals(1, monitor.stops);
    }
}
