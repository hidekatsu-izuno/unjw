// SPDX-License-Identifier: Apache-2.0
package others;

import java.beans.beancontext.*;
import java.io.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"removal", "deprecation", "unchecked"})
class BeanServiceHierarchyTest {
    private static class Provider implements BeanContextServiceProvider, Serializable {
        int used;
        public Object getService(BeanContextServices context, Object user, Class<?> service, Object selector) {
            if (!"blue".equals(selector)) return null;
            used++;
            return "blue";
        }
        public void releaseService(BeanContextServices context, Object user, Object service) { used--; }
        public Iterator<?> getCurrentServiceSelectors(BeanContextServices context, Class<?> type) {
            return List.of("blue").iterator();
        }
    }

    private static class Services extends BeanContextServicesSupport {
        transient int created, removed, initialized, restored;
        public synchronized void initialize() {
            super.initialize();
            initialized++;
        }
        protected BCSChild createBCSChild(Object child, Object peer) {
            created++;
            return super.createBCSChild(child, peer);
        }
        protected BCSSServiceProvider createBCSSServiceProvider(Class<?> type, BeanContextServiceProvider provider) {
            return super.createBCSSServiceProvider(type, provider);
        }
        protected void childJustRemovedHook(Object child, BCSChild entry) {
            super.childJustRemovedHook(child, entry);
            removed++;
        }
        protected synchronized void initializeBeanContextResources() {
            super.initializeBeanContextResources();
            assertNotNull(proxy);
        }
        protected synchronized void releaseBeanContextResources() {
            super.releaseBeanContextResources();
            assertEquals(children.isEmpty(), proxy != null);
        }
        protected synchronized void bcsPreSerializationHook(ObjectOutputStream output) throws IOException {
            super.bcsPreSerializationHook(output);
        }
        protected synchronized void bcsPreDeserializationHook(ObjectInputStream input)
                throws IOException, ClassNotFoundException {
            super.bcsPreDeserializationHook(input);
            restored = services.size();
        }
        void checkProvider(BeanContextServiceProvider expected) throws Exception {
            var entry = services.get(String.class);
            assertSame(expected, InvocationEvidence.readField(entry, "serviceProvider"));
            var getter = BCSSServiceProvider.class.getDeclaredMethod("getServiceProvider");
            getter.setAccessible(true);
            var actual = (BeanContextServiceProvider) getter.invoke(entry);
            InvocationEvidence.record(getter);
            assertSame(expected, actual);
            assertEquals("blue", actual.getCurrentServiceSelectors(this, String.class).next());
            var value = actual.getService(this, this, String.class, "blue");
            assertEquals("blue", value);
            actual.releaseService(this, this, value);
        }

        void useParent(Provider provider) {
            assertSame(this, getChildBeanContextServicesListener(this));
            assertNull(getChildBeanContextServicesListener(provider));
            assertEquals("blue", proxy.getCurrentServiceSelectors(this, String.class).next());
            assertNull(proxy.getService(this, this, String.class, "red"));
            assertEquals(0, provider.used);
            var value = proxy.getService(this, this, String.class, "blue");
            assertEquals("blue", value);
            assertEquals(1, provider.used);
            proxy.releaseService(this, this, value);
            assertEquals(0, provider.used);
        }
        void announce(Class<?> type) {
            fireServiceAdded(new BeanContextServiceAvailableEvent(this, type));
        }
    }

    @Test void removingChildReleasesAllOutstandingReferences() throws Exception {
        var context = new Services();
        var provider = new Provider();
        var child = new BeanContextChildSupport();
        assertEquals(1, context.initialized);
        context.addService(String.class, provider);
        assertTrue(context.add(child));
        assertFalse(context.add(child));
        assertEquals(1, context.created);
        BeanContextServiceRevokedListener listener = event -> fail("unexpected revocation");
        for (int i = 0; i < 2; i++) {
            assertEquals("blue", context.getService(child, this, String.class, "blue", listener));
        }
        assertEquals(2, provider.used);
        assertTrue(context.remove(child));
        assertEquals(0, provider.used);
        assertFalse(context.remove(child));
        assertEquals(1, context.removed);
    }

    @Test void proxyAcquiresFromParentOnlyWhileAttached() {
        var root = new BeanContextServicesSupport();
        var nested = new Services();
        var provider = new Provider();
        root.addService(String.class, provider);
        assertFalse(nested.hasService(String.class));
        nested.add(new BeanContextChildSupport());
        root.add(nested);
        assertTrue(nested.hasService(String.class));
        nested.useParent(provider);
        root.remove(nested);
        assertFalse(nested.hasService(String.class));
    }

    @Test void restoredContextCanResolveAndReleaseTheRegisteredService() throws Exception {
        var context = new Services();
        context.addService(String.class, new Provider());
        var bytes = new ByteArrayOutputStream();
        try (var out = new ObjectOutputStream(bytes)) { out.writeObject(context); }
        try (var in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            var restored = (Services) in.readObject();
            assertEquals(1, restored.restored);
            var child = new BeanContextChildSupport();
            restored.add(child);
            var value = restored.getService(child, child, String.class, "blue", event -> fail());
            assertEquals("blue", value);
            restored.releaseService(child, child, value);
            assertTrue(restored.remove(child));
        }
    }

    @Test void localServiceShadowsParentAnnouncementsUntilRevoked() {
        var root = new Services();
        var nested = new Services();
        var changes = new ArrayList<String>();
        nested.addBeanContextServicesListener(new BeanContextServicesListener() {
            public void serviceAvailable(BeanContextServiceAvailableEvent event) {
                changes.add("added " + event.getServiceClass().getSimpleName());
            }
            public void serviceRevoked(BeanContextServiceRevokedEvent event) {
                changes.add("removed " + event.getServiceClass().getSimpleName());
            }
        });
        nested.addService(String.class, new Provider());
        changes.clear();
        nested.serviceAvailable(new BeanContextServiceAvailableEvent(root, String.class));
        nested.serviceRevoked(new BeanContextServiceRevokedEvent(root, String.class, true));
        assertTrue(changes.isEmpty());
        nested.serviceAvailable(new BeanContextServiceAvailableEvent(root, Number.class));
        nested.serviceRevoked(new BeanContextServiceRevokedEvent(root, Number.class, false));
        nested.announce(Integer.class);
        assertEquals(List.of("added Number", "removed Number", "added Integer"), changes);
    }

    @Test void detachingAnEmptyContextHidesServicesEvenWhenTheProxyIsRetained() {
        var root = new BeanContextServicesSupport();
        var nested = new Services();
        root.addService(String.class, new Provider());
        root.add(nested);
        assertTrue(nested.hasService(String.class));
        assertTrue(root.remove(nested));
        assertNull(nested.getBeanContext());
        assertFalse(nested.hasService(String.class));
    }

    @Test void reRegistrationReplacesTheBackingServiceProvider() throws Exception {
        var context = new Services();
        var original = new Provider();
        var replacement = new Provider();
        assertTrue(context.addService(String.class, original));
        assertFalse(context.addService(String.class, replacement));
        context.checkProvider(original);
        assertEquals(0, original.used);
        context.revokeService(String.class, original, true);
        assertTrue(context.addService(String.class, replacement));
        context.checkProvider(replacement);
        assertEquals(0, replacement.used);
    }
}
