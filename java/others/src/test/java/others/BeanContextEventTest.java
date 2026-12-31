// SPDX-License-Identifier: Apache-2.0
package others;

import java.beans.*;
import java.beans.beancontext.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"removal", "deprecation", "unchecked"})
class BeanContextEventTest {
    private static class Group extends BeanContextServicesSupport {
        int savedServices() { return serializable; }
        int subscriptions() { return bcmListeners.size(); }

        void checkReadOnlyView(Object child) {
            var cursor = (BCSIterator) iterator();
            assertTrue(cursor.hasNext());
            assertSame(child, cursor.next());
            cursor.remove();
            assertFalse(cursor.hasNext());
            assertThrows(NoSuchElementException.class, cursor::next);
            assertTrue(contains(child));
        }

        void invalidate(BeanContextServiceRevokedEvent event) {
            proxy.serviceRevoked(event);
        }
    }

    private static class Membership extends BeanContextMembershipEvent {
        Membership(BeanContext owner, Object[] items) { super(owner, items); }
        List<?> snapshot() { return List.copyOf(children); }
    }

    private static class Forwarded extends BeanContextEvent {
        Forwarded(BeanContext source) { super(source); }
        BeanContext previous() { return propagatedFrom; }
    }

    @Test void membershipViewCannotBypassRemovalAndDuplicateSubscriptionsAreIgnored() throws Exception {
        var group = new Group();
        var updates = new ArrayList<String>();
        BeanContextMembershipListener observer = new BeanContextMembershipListener() {
            public void childrenAdded(BeanContextMembershipEvent event) { updates.add("+" + event.size()); }
            public void childrenRemoved(BeanContextMembershipEvent event) { updates.add("-" + event.size()); }
        };
        group.addBeanContextMembershipListener(observer);
        group.addBeanContextMembershipListener(observer);
        assertEquals(1, group.subscriptions());
        var child = new BeanContextChildSupport();
        group.add(child);
        group.checkReadOnlyView(child);
        var move = new PropertyChangeEvent(child, "beanContext", group, null);
        group.propertyChange(move);
        assertTrue(group.contains(child));
        group.vetoableChange(move);
        group.propertyChange(move);
        assertFalse(group.contains(child));
        assertEquals(List.of("+1", "-1"), updates);
        group.removeBeanContextMembershipListener(observer);
        assertEquals(0, group.subscriptions());
        group.add(new Object());
        assertEquals(2, updates.size());
    }

    @Test void forwardingKeepsTheOriginalSourceAndTheMembershipBatch() {
        var group = new Group();
        var child = new Group();
        var event = new Forwarded(child);
        assertFalse(event.isPropagated());
        event.setPropagatedFrom(group);
        assertSame(group, event.previous());
        assertSame(child, event.getBeanContext());
        assertTrue(event.isPropagated());
        event.setPropagatedFrom(null);
        assertNull(event.previous());
        assertFalse(event.isPropagated());
        var batch = new Membership(group, new Object[]{"a", "b"});
        BeanContextMembershipListener recipient = new BeanContextMembershipListener() {
            public void childrenAdded(BeanContextMembershipEvent e) { e.iterator().forEachRemaining(group::add); }
            public void childrenRemoved(BeanContextMembershipEvent e) { e.iterator().forEachRemaining(group::remove); }
        };
        assertEquals(List.of("a", "b"), batch.snapshot());
        recipient.childrenAdded(batch);
        assertTrue(group.containsAll(batch.snapshot()));
        recipient.childrenRemoved(batch);
        assertTrue(group.isEmpty());
    }

    private static class Available extends BeanContextServiceAvailableEvent {
        Available(BeanContextServices context) { super(context, String.class); }
        Class<?> type() { return serviceClass; }
    }

    private static class Revoked extends BeanContextServiceRevokedEvent {
        Revoked(BeanContextServices context) { super(context, String.class, true); }
        Class<?> type() { return serviceClass; }
    }

    private static class Provider implements BeanContextServiceProvider, java.io.Serializable {
        public Iterator<?> getCurrentServiceSelectors(BeanContextServices group, Class<?> type) {
            return List.of("standard").iterator();
        }
        public Object getService(BeanContextServices group, Object requester, Class<?> type, Object selector) {
            return "standard".equals(selector) ? "value" : null;
        }
        public void releaseService(BeanContextServices group, Object requester, Object service) {}
    }

    @Test void revocationOnlyReachesClientsWithAnOutstandingDelegatedService() throws Exception {
        var parent = new Group();
        var nested = new Group();
        parent.add(nested);
        var child = new BeanContextChildSupport();
        nested.add(child);
        var provider = new Provider();
        parent.addService(String.class, provider);
        assertEquals(1, parent.savedServices());
        var available = new Available(parent);
        child.serviceAvailable(available);
        assertSame(nested, child.getBeanContext());
        assertEquals("standard", available.getCurrentServiceSelectors().next());
        var events = new ArrayList<Class<?>>();
        var service = nested.getService(child, this, available.type(), "standard",
                event -> events.add(event.getServiceClass()));
        assertEquals("value", service);
        var revoked = new Revoked(parent);
        assertSame(available.type(), revoked.type());
        nested.invalidate(revoked);
        assertEquals(List.of(String.class), events);
        child.serviceRevoked(revoked);
        parent.revokeService(revoked.type(), provider, true);
        assertEquals(0, parent.savedServices());
        assertFalse(nested.hasService(String.class));
        assertEquals(1, events.size());
    }
}
