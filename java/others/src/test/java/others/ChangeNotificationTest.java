// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class ChangeNotificationTest {
    static class Edit extends Observable {
        Edit() { super(); }
        void begin() { setChanged(); }
        void rollback() { clearChanged(); }
    }

    interface Listener extends EventListener { void receive(String value); }

    static class Prefix extends EventListenerProxy<Listener> implements Observer {
        Prefix(Listener sink) { super(sink); }
        public void update(Observable source, Object value) {
            getListener().receive((source.hasChanged() ? "pending:" : "committed:") + value);
        }
    }

    @Test void rollbackAndReentrantNotificationDeliverNothing() {
        var edit = new Edit();
        var seen = new ArrayList<String>();
        Observer proxy = new Prefix(seen::add);
        Observer relay = (source, data) -> {
            proxy.update(source, data);
            source.notifyObservers("reentrant");
        };
        edit.addObserver(relay);
        edit.addObserver(relay);
        edit.begin();
        edit.rollback();
        edit.notifyObservers("discarded");
        assertTrue(seen.isEmpty());
        edit.begin();
        edit.notifyObservers("saved");
        assertEquals(List.of("committed:saved"), seen);
    }

    @Test void cancellationPreventsSchedulingAfterExplicitExecution() {
        var seen = new ArrayList<Integer>();
        class Job extends TimerTask {
            Job() { super(); }
            public void run() { seen.add(seen.size()); }
        }
        TimerTask job = new Job();
        job.run();
        assertFalse(job.cancel());
        var timer = new Timer(true);
        try {
            assertThrows(IllegalStateException.class, () -> timer.schedule(job, 0));
            assertEquals(List.of(0), seen);
        } finally {
            timer.cancel();
        }
    }
}
