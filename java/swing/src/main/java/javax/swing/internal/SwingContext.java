package javax.swing.internal;

import java.awt.EventQueue;
import java.awt.Toolkit;
import java.util.HashMap;
import java.util.Map;
import java.util.WeakHashMap;

/** Swing state shared by callers using the same AWT event queue. */
public final class SwingContext {
    private static final Map<EventQueue, SwingContext> contexts = new WeakHashMap<>();
    private final Map<Object, Object> values = new HashMap<>();

    private SwingContext() {}

    public static SwingContext current() {
        EventQueue queue = Toolkit.getDefaultToolkit().getSystemEventQueue();
        synchronized (contexts) {
            return contexts.computeIfAbsent(queue, key -> new SwingContext());
        }
    }

    public synchronized Object get(Object key) {
        return values.get(key);
    }

    public synchronized void put(Object key, Object value) {
        values.put(key, value);
    }

    public synchronized Object remove(Object key) {
        return values.remove(key);
    }
}
