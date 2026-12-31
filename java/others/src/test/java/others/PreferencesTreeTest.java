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
    // Use the SPI to make out-of-band changes as a second store client would.
    private abstract static class Store extends AbstractPreferences {
        Store(Store owner, String name) { super(owner, name); }

        void verifyExternalChanges() throws BackingStoreException {
            putSpi("Size", "12");
            putSpi("size", "19");
            assertEquals(12, getInt("Size", -1));
            assertEquals(19, getInt("size", -1));
            removeSpi("Size");
            assertEquals(-1, getInt("Size", -1));
            putBoolean("flag", true);
            assertEquals("true", getSpi("flag"));
            assertArrayEquals(new String[]{"flag", "size"}, keysSpi());
            clear();
            assertEquals(0, keysSpi().length);
            assertEquals(0, keys().length);
        }

        void verifyCachedAndUncachedNodes() throws BackingStoreException {
            Store uncached = (Store) childSpi("remote");
            assertEquals(0, cachedChildren().length);
            assertArrayEquals(new String[]{"remote"}, childrenNamesSpi());
            assertTrue(nodeExists("remote"));
            assertSame(uncached, node("remote"));
            assertEquals(1, cachedChildren().length);
            var temporary = (Store) childSpi("temporary");
            assertArrayEquals(new String[]{"remote", "temporary"}, childrenNames());
            temporary.removeNodeSpi();
            assertFalse(nodeExists("temporary"));
            assertArrayEquals(new String[]{"remote"}, childrenNames());
        }

        void flushAndSyncHere() throws BackingStoreException {
            flushSpi();
            syncSpi();
        }
    }

    private static final class Node extends Store {
        private final Map<String, String> values = new TreeMap<>();
        private final Map<String, Node> children = new TreeMap<>();
        private final Node owner;
        private final boolean user;
        int writes;
        int syncs;

        Node(Node owner, String name) {
            this(owner, name, owner == null || owner.user);
        }

        Node(Node owner, String name, boolean user) {
            super(owner, name);
            this.user = user;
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
        public boolean isUserNode() { return user; }
    }

    private final AbstractPreferences root = new Node(null, "");

    static class ReadOnly extends Preferences {
        final Preferences node;
        ReadOnly(Preferences node) { super(); this.node = node; }
        private UnsupportedOperationException readOnly() { return new UnsupportedOperationException("read only"); }
        public int getInt(String key, int fallback) { return node.getInt(key, fallback); }
        public void putInt(String key, int value) { throw readOnly(); }
        public long getLong(String key, long fallback) { return node.getLong(key, fallback); }
        public void putLong(String key, long value) { throw readOnly(); }
        public boolean getBoolean(String key, boolean fallback) { return node.getBoolean(key, fallback); }
        public void putBoolean(String key, boolean value) { throw readOnly(); }
        public float getFloat(String key, float fallback) { return node.getFloat(key, fallback); }
        public void putFloat(String key, float value) { throw readOnly(); }
        public double getDouble(String key, double fallback) { return node.getDouble(key, fallback); }
        public void putDouble(String key, double value) { throw readOnly(); }
        public byte[] getByteArray(String key, byte[] fallback) { return node.getByteArray(key, fallback); }
        public void putByteArray(String key, byte[] value) { throw readOnly(); }
        public String get(String key, String fallback) { return node.get(key, fallback); }
        public void put(String key, String value) { throw readOnly(); }
        public void remove(String key) { throw readOnly(); }
        public void clear() { throw readOnly(); }
        public void removeNode() { throw readOnly(); }
        public String[] keys() throws BackingStoreException { return node.keys(); }
        public String[] childrenNames() throws BackingStoreException { return node.childrenNames(); }
        public Preferences parent() { return node.parent() == null ? null : new ReadOnly(node.parent()); }
        public Preferences node(String path) {
            try {
                if (!nodeExists(path)) throw readOnly();
                return new ReadOnly(node.node(path));
            } catch (BackingStoreException e) { throw new IllegalStateException(e); }
        }
        public boolean nodeExists(String path) throws BackingStoreException { return node.nodeExists(path); }
        public String name() { return node.name(); }
        public String absolutePath() { return node.absolutePath(); }
        public boolean isUserNode() { return node.isUserNode(); }
        public String toString() { return node.toString(); }
        public void flush() throws BackingStoreException { node.flush(); }
        public void sync() throws BackingStoreException { node.sync(); }
        public void addPreferenceChangeListener(PreferenceChangeListener listener) { throw readOnly(); }
        public void removePreferenceChangeListener(PreferenceChangeListener listener) { throw readOnly(); }
        public void addNodeChangeListener(NodeChangeListener listener) { throw readOnly(); }
        public void removeNodeChangeListener(NodeChangeListener listener) { throw readOnly(); }
        public void exportNode(java.io.OutputStream out) throws java.io.IOException, BackingStoreException {
            node.exportNode(out);
        }
        public void exportSubtree(java.io.OutputStream out) throws java.io.IOException, BackingStoreException {
            node.exportSubtree(out);
        }
    }

    @Test void readOnlyViewFollowsChangesWithoutAllowingWritesViaChildOrParent() throws Exception {
        Preferences view = new ReadOnly(root);
        root.node("settings").putInt("size", 7);
        Preferences settings = view.node("settings");
        assertEquals(7, settings.getInt("size", 0));
        assertThrows(UnsupportedOperationException.class, () -> settings.putInt("size", 9));
        assertThrows(UnsupportedOperationException.class, () -> settings.parent().clear());
        assertThrows(UnsupportedOperationException.class, () -> view.node("missing"));
        assertFalse(root.nodeExists("missing"));
        root.node("settings").putInt("size", 11);
        assertEquals(11, settings.getInt("size", 0));
    }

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
        PreferenceChangeListener sink = changes::add;
        PreferenceChangeListener listener = event -> {
            if (event.getKey().equals("key")) sink.preferenceChange(event);
        };
        var listeners = new javax.swing.event.EventListenerList();
        listeners.add(PreferenceChangeListener.class, listener);
        EventListener target = InvocationEvidence.observed(EventListener.class,
                listeners.getListeners(PreferenceChangeListener.class)[0]);
        root.addPreferenceChangeListener((PreferenceChangeListener) target);
        root.put("other", "ignored");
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
        NodeChangeListener sink = new NodeChangeListener() {
            public void childAdded(NodeChangeEvent e) { events.add("+" + e.getChild().name()); }
            public void childRemoved(NodeChangeEvent e) { events.add("-" + e.getChild().name()); }
        };
        NodeChangeListener listener = new NodeChangeListener() {
            public void childAdded(NodeChangeEvent e) {
                if (e.getParent() == root) sink.childAdded(e);
            }
            public void childRemoved(NodeChangeEvent e) {
                if (e.getParent() == root) sink.childRemoved(e);
            }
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

    @Test void storageChangesAreVisibleAndClearReachesTheBackingStore() throws Exception {
        new Node(null, "").verifyExternalChanges();
    }

    @Test void childNamesMergeUncachedStorageAndLiveChildren() throws Exception {
        new Node(null, "").verifyCachedAndUncachedNodes();
    }

    @Test void recursiveFlushAndSyncVisitEachCachedChildExactlyOnce() throws Exception {
        var parent = new Node(null, "");
        var leaf = (Node) parent.node("branch/leaf");
        parent.flushAndSyncHere();
        assertEquals(0, leaf.writes);
        assertEquals(0, leaf.syncs);
        parent.flush();
        parent.sync();
        assertEquals(2, parent.writes);
        assertEquals(2, parent.syncs);
        assertEquals(1, leaf.writes);
        assertEquals(1, leaf.syncs);
    }

    @Test void userAndSystemTreesKeepIndependentValuesAtTheSamePath() throws Exception {
        PreferencesFactory factory = new PreferencesFactory() {
            final Preferences user = new Node(null, "");
            final Preferences system = new Node(null, "", false);
            public Preferences userRoot() { return user; }
            public Preferences systemRoot() { return system; }
        };
        assertFalse(factory.systemRoot().node("editor").isUserNode());
        assertTrue(factory.userRoot().node("editor").isUserNode());
        factory.systemRoot().node("editor").putInt("columns", 80);
        factory.userRoot().node("editor").putInt("columns", 120);
        factory.userRoot().node("editor").removeNode();
        assertFalse(factory.userRoot().nodeExists("editor"));
        assertEquals(80, factory.systemRoot().node("editor").getInt("columns", 0));
    }
}
