// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.TimeUnit;
import java.util.prefs.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class PreferencesTreeTest {
    private static final class Node extends AbstractPreferences {
        private final Map<String, String> values = new TreeMap<>();
        private final Map<String, Node> children = new TreeMap<>();
        private final Node owner;
        int writes;
        int syncs;

        Node(Node owner, String name) {
            super(owner, name);
            this.owner = owner;
            newNode = owner != null;
        }

        protected void putSpi(String key, String value) { values.put(key, value); }
        protected String getSpi(String key) { return values.get(key); }
        protected void removeSpi(String key) { values.remove(key); }
        protected void removeNodeSpi() { owner.children.remove(name()); }
        protected String[] keysSpi() { return values.keySet().toArray(String[]::new); }
        protected String[] childrenNamesSpi() { return children.keySet().toArray(String[]::new); }
        protected Node childSpi(String name) { return children.computeIfAbsent(name, n -> new Node(this, n)); }
        protected void flushSpi() { writes++; }
        protected void syncSpi() { syncs++; }
        public boolean isUserNode() { return true; }
    }

    private final AbstractPreferences root = new Node(null, "");

    @Test
    void typedStorageUsesTextAndFallsBackOnMalformedValues() throws Exception {
        root.putLong("long", Long.MIN_VALUE);
        root.putFloat("float", -0.0f);
        root.putDouble("double", Double.MAX_VALUE);
        root.putBoolean("boolean", true);
        byte[] bytes = {0, 1, -1};
        root.putByteArray("bytes", bytes);
        assertEquals("AAH/", root.get("bytes", ""));
        assertArrayEquals(bytes, root.getByteArray("bytes", null));
        assertEquals(Long.MIN_VALUE, root.getLong("long", 42));
        assertEquals(-0.0f, root.getFloat("float", 1));
        assertEquals(Double.MAX_VALUE, root.getDouble("double", 1));
        assertTrue(root.getBoolean("boolean", false));
        root.remove("bytes");
        assertArrayEquals(new String[]{"boolean", "double", "float", "long"}, root.keys());
        root.put("invalid", "?");
        assertEquals(42, root.getLong("invalid", 42));
        assertEquals(2.5f, root.getFloat("invalid", 2.5f));
        assertEquals(7.5, root.getDouble("invalid", 7.5));
        assertTrue(root.getBoolean("invalid", true));
        assertArrayEquals(bytes, root.getByteArray("invalid", bytes));
    }

    @Test
    void changeListenersObserveTheOriginalNodeAndValue() throws Exception {
        var changes = new LinkedBlockingQueue<PreferenceChangeEvent>();
        PreferenceChangeListener listener = changes::add;
        root.addPreferenceChangeListener(listener);
        root.put("key", "value");
        PreferenceChangeEvent event = changes.poll(5, TimeUnit.SECONDS);
        assertNotNull(event);
        assertSame(root, event.getNode());
        assertEquals("key", event.getKey());
        assertEquals("value", event.getNewValue());
        root.removePreferenceChangeListener(listener);
        assertThrows(IllegalArgumentException.class, () -> root.removePreferenceChangeListener(listener));
    }

    @Test
    void removedNodesStopAcceptingWrites() throws Exception {
        var events = new LinkedBlockingQueue<String>();
        NodeChangeListener listener = new NodeChangeListener() {
            public void childAdded(NodeChangeEvent e) { events.add("+" + e.getChild().name()); }
            public void childRemoved(NodeChangeEvent e) { events.add("-" + e.getChild().name()); }
        };
        root.addNodeChangeListener(listener);
        AbstractPreferences child = (AbstractPreferences) root.node("branch");
        assertEquals("+branch", events.poll(5, TimeUnit.SECONDS));
        child.removeNode();
        assertEquals("-branch", events.poll(5, TimeUnit.SECONDS));
        assertFalse(root.nodeExists("branch"));
        assertThrows(IllegalStateException.class, () -> child.put("test", "deleted"));
        root.removeNodeChangeListener(listener);
        assertThrows(IllegalArgumentException.class, () -> root.removeNodeChangeListener(listener));
    }

    @Test
    void subtreeExportIncludesDescendantsAndEscapesText() throws Exception {
        Node child = (Node) root.node("branch");
        child.put("key", "a&b");
        assertEquals("User Preference Node: /", root.toString());
        root.flush();
        root.sync();
        assertEquals(1, child.writes);
        assertEquals(1, child.syncs);
        var out = new ByteArrayOutputStream();
        root.exportNode(out);
        assertFalse(out.toString(StandardCharsets.UTF_8).contains("branch"));
        out.reset();
        root.exportSubtree(out);
        String xml = out.toString(StandardCharsets.UTF_8);
        assertTrue(xml.contains("branch"));
        assertTrue(xml.contains("a&amp;b"));
    }
}
