// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.management.*;
import javax.management.timer.Timer;
import javax.management.timer.TimerMBean;
import javax.management.monitor.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ManagementTimerTest {
    @Test void cancellationByIdAndTypeKeepsUnrelatedNotifications() throws Exception {
        var timer = new Timer();
        TimerMBean api = timer;
        api.setSendPastNotifications(true);
        assertTrue(api.getSendPastNotifications());
        Date date = new Date(System.currentTimeMillis() + 600000);
        long expected = date.getTime();
        var single = timer.addNotification("task", "once", "data", date);
        var repeating = timer.addNotification("task", "again", null, date, 1000, 3, true);
        var unrelated = timer.addNotification("other", "other", null, date);
        date.setTime(0);
        assertEquals(expected, timer.getDate(single).getTime());
        assertEquals(3, timer.getNbNotifications());
        assertEquals(Set.of(single, repeating), Set.copyOf(timer.getNotificationIDs("task")));
        assertEquals("once", timer.getNotificationMessage(single));
        assertEquals("task", timer.getNotificationType(single));
        assertEquals("data", timer.getNotificationUserData(single));
        assertEquals(0L, timer.getPeriod(single));
        assertEquals(1000L, timer.getPeriod(repeating));
        assertEquals(3L, timer.getNbOccurences(repeating));
        assertTrue(timer.getFixedRate(repeating));
        timer.removeNotification(single);
        assertNull(timer.getDate(single));
        assertThrows(InstanceNotFoundException.class, () -> timer.removeNotification(single));
        timer.removeNotifications("task");
        assertEquals(List.of(unrelated), timer.getAllNotificationIDs());
        assertThrows(InstanceNotFoundException.class, () -> timer.removeNotifications("task"));
        api.stop();
    }

    @Test @SuppressWarnings("deprecation")
    void replacingLegacyObservedObjectResetsTheSet() throws Exception {
        var first = new ObjectName("test:id=first");
        var second = new ObjectName("test:id=second");
        var gauge = new GaugeMonitor();
        Monitor monitor = gauge;
        monitor.addObservedObject(first);
        monitor.addObservedObject(second);
        assertTrue(monitor.containsObservedObject(first));
        monitor.setObservedObject(second);
        assertSame(second, monitor.getObservedObject());
        assertArrayEquals(new ObjectName[]{second}, monitor.getObservedObjects());
        assertFalse(monitor.containsObservedObject(first));
        assertTrue(monitor.getGranularityPeriod() > 0);
        GaugeMonitorMBean limits = gauge;
        limits.setThresholds(12, 4);
        assertThrows(IllegalArgumentException.class, () -> limits.setThresholds(1, 3));
        assertEquals(12, limits.getHighThreshold());
        assertEquals(4, limits.getLowThreshold());
        assertFalse(gauge.getDifferenceMode());
        assertTrue(gauge.getNotificationInfo().length > 0);
        assertEquals(gauge.getDerivedGaugeTimeStamp(second), gauge.getDerivedGaugeTimeStamp());
        gauge.start();
        try { assertTrue(gauge.isActive()); } finally { gauge.stop(); }
        assertFalse(gauge.isActive());
    }

    @Test @SuppressWarnings("deprecation")
    void stringMonitorCanRestartAndCounterRejectsNegativeThresholds() throws Exception {
        var string = new StringMonitor();
        var name = new ObjectName("test:id=a");
        string.addObservedObject(name);
        assertTrue(string.getNotificationInfo().length > 0);
        assertEquals(string.getDerivedGaugeTimeStamp(name), string.getDerivedGaugeTimeStamp());
        string.start();
        try { assertTrue(string.isActive()); } finally { string.stop(); }
        MonitorMBean api = string;
        api.start();
        try { assertTrue(api.isActive()); } finally { api.stop(); }
        var counter = new CounterMonitor();
        counter.setThreshold(10);
        assertEquals(10, counter.getInitThreshold());
        assertThrows(IllegalArgumentException.class, () -> counter.setThreshold(-1));
        assertEquals(10, counter.getInitThreshold());
        assertTrue(counter.getNotificationInfo().length > 0);
    }
}
