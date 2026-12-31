// SPDX-License-Identifier: Apache-2.0
package others;

import java.beans.*;
import java.beans.beancontext.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"removal", "deprecation"})
class BeanChangeBehaviorTest {
    @Test void vetoRollsBackListenersThatAlreadyAcceptedTheChange() throws Exception {
        var support = new VetoableChangeSupport(this);
        List<String> log = new ArrayList<>();
        VetoableChangeListener audit = event -> log.add(event.getOldValue() + ">" + event.getNewValue());
        VetoableChangeListener deny = event -> { throw new PropertyVetoException("denied", event); };
        support.addVetoableChangeListener(audit);
        support.addVetoableChangeListener("count", deny);
        var failure = assertThrows(PropertyVetoException.class, () -> support.fireVetoableChange("count", 1, 2));
        assertEquals("count", failure.getPropertyChangeEvent().getPropertyName());
        assertEquals(List.of("1>2", "2>1"), log);
        support.removeVetoableChangeListener("count", deny);
        support.fireVetoableChange("count", 1, 2);
        support.fireVetoableChange("enabled", false, true);
        support.fireVetoableChange("same", "text", "text");
        support.fireVetoableChange(new PropertyChangeEvent(this, "name", "a", "b"));
        support.removeVetoableChangeListener(audit);
        support.fireVetoableChange("count", 2, 3);
        assertEquals(List.of("1>2", "2>1", "1>2", "false>true", "a>b"), log);
    }

    @Test void indexedChangesKeepTheirPositionThroughAProxy() {
        var support = new PropertyChangeSupport(this);
        var received = new ArrayList<PropertyChangeEvent>();
        var proxy = new PropertyChangeListenerProxy("items", received::add);
        support.addPropertyChangeListener(proxy);
        support.fireIndexedPropertyChange("items", 2, 7, 8);
        support.fireIndexedPropertyChange("items", 5, "before", "after");
        support.fireIndexedPropertyChange("items", 3, 7, 7);
        support.fireIndexedPropertyChange("other", 1, 4, 5);
        assertEquals(2, received.size());
        assertEquals(2, ((IndexedPropertyChangeEvent) received.getFirst()).getIndex());
        assertEquals(5, ((IndexedPropertyChangeEvent) received.getLast()).getIndex());
        assertEquals("after", received.getLast().getNewValue());
        support.removePropertyChangeListener(proxy);
        var direct = new PropertyChangeEvent(this, "direct", 2, 4);
        proxy.propertyChange(direct);
        assertSame(direct, received.getLast());
    }

    @Test void editorNotifiesUntilListenerIsDetached() {
        var editor = new PropertyEditorSupport(this);
        var updates = new ArrayList<>();
        PropertyChangeListener listener = e -> {
            assertSame(this, e.getSource());
            updates.add(editor.getValue());
        };
        editor.addPropertyChangeListener(listener);
        editor.setValue("first");
        editor.removePropertyChangeListener(listener);
        editor.setValue("second");
        assertEquals(List.of("first"), updates);
        assertEquals("second", editor.getAsText());
    }

    private static class Child extends BeanContextChildSupport {
        final List<BeanContext> acquired = new ArrayList<>();
        final List<BeanContext> released = new ArrayList<>();
        @Override protected void initializeBeanContextResources() {
            super.initializeBeanContextResources();
            acquired.add(beanContext);
        }
        @Override protected void releaseBeanContextResources() {
            released.add(beanContext);
            super.releaseBeanContextResources();
        }
        void verifyRejected() {
            assertSame(this, beanContextChildPeer);
            assertTrue(rejectedSetBCOnce);
            assertNull(beanContext);
            assertTrue(pcSupport.hasListeners("beanContext"));
            assertTrue(vcSupport.hasListeners("beanContext"));
        }
    }

    @Test void movingChildReleasesOldResourcesBeforeAdoptingNewContext() throws Exception {
        var child = new Child();
        var first = new BeanContextSupport();
        var second = new BeanContextSupport();
        var updates = new ArrayList<>();
        PropertyChangeListener observer = e -> updates.add(e.getNewValue());
        VetoableChangeListener veto = e -> { throw new PropertyVetoException("busy", e); };
        child.addPropertyChangeListener("beanContext", observer);
        child.addVetoableChangeListener("beanContext", veto);
        assertThrows(PropertyVetoException.class, () -> child.setBeanContext(first));
        child.verifyRejected();
        child.removeVetoableChangeListener("beanContext", veto);
        child.setBeanContext(first);
        child.setBeanContext(first);
        child.setBeanContext(second);
        child.removePropertyChangeListener("beanContext", observer);
        child.setBeanContext(null);
        assertEquals(List.of(first, second), updates);
        assertEquals(List.of(first, second), child.acquired);
        assertEquals(List.of(first, second), child.released);
    }

    private static class Registry extends BeanContextServicesSupport {
        void addSilently(BeanContextServiceProvider provider) {
            assertTrue(super.addService(String.class, provider, false));
            assertTrue(services.containsKey(String.class));
            assertEquals(1, bcsListeners.size());
            assertNull(proxy);
        }
        void announce() { super.fireServiceAdded(String.class); }
        void revokeNotice() { super.fireServiceRevoked(String.class, false); }
        void forward(BeanContextServiceRevokedEvent event) { super.fireServiceRevoked(event); }
    }

    @Test void silentRegistrationAndExplicitServiceNotificationsAreIndependent() {
        var registry = new Registry();
        var listener = new BeanContextServicesListener() {
            final List<String> log = new ArrayList<>();
            public void serviceAvailable(BeanContextServiceAvailableEvent event) {
                log.add("+" + event.getServiceClass().getSimpleName());
            }
            public void serviceRevoked(BeanContextServiceRevokedEvent event) {
                log.add("-" + event.isCurrentServiceInvalidNow());
            }
        };
        registry.addBeanContextServicesListener(listener);
        registry.addSilently(new StringProvider());
        assertTrue(listener.log.isEmpty());
        registry.announce();
        registry.revokeNotice();
        registry.forward(new BeanContextServiceRevokedEvent(registry, String.class, true));
        assertEquals(List.of("+String", "-false", "-true"), listener.log);
        assertTrue(registry.hasService(String.class));
        registry.removeBeanContextServicesListener(listener);
        registry.announce();
        assertEquals(3, listener.log.size());
    }

    private static class StringProvider implements BeanContextServiceProvider {
        public Object getService(BeanContextServices context, Object client, Class<?> type, Object key) { return "x"; }
        public void releaseService(BeanContextServices context, Object client, Object service) {}
        public Iterator<?> getCurrentServiceSelectors(BeanContextServices context, Class<?> type) {
            return Collections.emptyIterator();
        }
    }
}
