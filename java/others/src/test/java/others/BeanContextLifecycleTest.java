// SPDX-License-Identifier: Apache-2.0

package others;

import java.beans.*;
import java.beans.beancontext.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"removal", "deprecation", "unchecked"})
class BeanContextLifecycleTest {
    private static class Children extends BeanContextSupport {
        void checkChild(BeanContextChild child) {
            assertTrue(validatePendingAdd(child));
            assertTrue(add(child));
            assertArrayEquals(new Object[]{child}, copyChildren());
            assertEquals(1, children.size());
            assertSame(children.get(child), InvocationEvidence.observed(BCSChild.class, bcsChildren().next()));
            assertSame(child, getChildBeanContextChild(child));
            assertSame(child, getChildSerializable(child));
            assertNull(getChildVisibility(child));
            assertNull(getChildPropertyChangeListener(child));
            assertNull(getChildVetoableChangeListener(child));
            assertNull(getChildBeanContextMembershipListener(child));
            assertTrue(validatePendingRemove(child));
            assertTrue(remove(child, true));
            assertFalse(bcsChildren().hasNext());
        }

        void checkState() {
            assertEquals(getLocale(), locale);
            assertEquals(isDesignTime(), designTime);
            dontUseGui();
            assertFalse(okToUseGui);
            okToUseGui();
            assertTrue(okToUseGui);
            assertTrue(classEquals(String.class, String.class));
            assertFalse(classEquals(String.class, Integer.class));
        }

        void notifyListeners(BeanContextMembershipEvent event) {
            fireChildrenAdded(event);
            fireChildrenRemoved(event);
        }
    }

    @Test
    void constructionUsesPeerAndInitialSettings() throws Exception {
        BeanContextSupport context = new BeanContextSupport(null, Locale.JAPAN, true, false);
        assertSame(context, context.getBeanContextPeer());
        assertSame(context, new BeanContextSupport(context).getBeanContextPeer());
        assertEquals(Locale.US, new BeanContextSupport(null, Locale.US).getLocale());
        assertTrue(new BeanContextSupport(null, Locale.US, true).isDesignTime());
        assertTrue(context.isDesignTime());
        context.setDesignTime(false);
        assertFalse(context.isDesignTime());
        assertEquals(Locale.JAPAN, context.getLocale());
        context.setLocale(Locale.CANADA);
        assertEquals(Locale.CANADA, context.getLocale());
        assertThrows(UnsupportedOperationException.class, context::clear);
        new Children().checkState();
    }

    @Test
    void addingAndRemovingUpdatesMembershipAndChildBackReference() {
        Children context = new Children();
        BeanContext api = context;
        BeanContextChild child = new BeanContextChildSupport();
        List<String> log = new ArrayList<>();
        BeanContextMembershipListener listener = new BeanContextMembershipListener() {
            public void childrenAdded(BeanContextMembershipEvent event) {
                assertSame(context, event.getBeanContext());
                assertArrayEquals(new Object[]{child}, event.toArray());
                log.add("added");
            }
            public void childrenRemoved(BeanContextMembershipEvent event) {
                assertTrue(event.contains(child));
                log.add("removed");
            }
        };
        api.addBeanContextMembershipListener(listener);
        context.checkChild(child);
        assertNull(child.getBeanContext());
        assertEquals(List.of("added", "removed"), log);
        context.notifyListeners(new BeanContextMembershipEvent(context, List.of(child)));
        assertEquals(4, log.size());
        api.removeBeanContextMembershipListener(listener);
        context.notifyListeners(new BeanContextMembershipEvent(context, new Object[]{child}));
        assertEquals(4, log.size());
        assertThrows(IllegalArgumentException.class, () -> context.getResource("missing", child));
        assertThrows(IllegalArgumentException.class, () -> context.getResourceAsStream("missing", child));
    }

    @Test
    void eventPropagationKeepsOriginalSource() {
        BeanContext source = new BeanContextSupport();
        BeanContext parent = new BeanContextSupport();
        BeanContextEvent event = new BeanContextMembershipEvent(source, List.of("a"));
        assertFalse(event.isPropagated());
        event.setPropagatedFrom(parent);
        assertTrue(event.isPropagated());
        assertSame(parent, event.getPropagatedFrom());
        assertSame(source, event.getBeanContext());
    }

    @Test
    void vetoPreventsTheFirstTransitionAndListenersCanBeRemoved() throws Exception {
        BeanContext target = new BeanContextSupport();
        BeanContextChildSupport support = new BeanContextChildSupport();
        assertSame(support, new BeanContextChildSupport(support).getBeanContextChildPeer());
        assertTrue(support.validatePendingSetBeanContext(target));
        BeanContextChild child = support;
        List<Object> observed = new ArrayList<>();
        PropertyChangeListener updates = event -> observed.add(event.getNewValue());
        VetoableChangeListener veto = event -> { throw new PropertyVetoException("denied", event); };
        child.addVetoableChangeListener("beanContext", veto);
        child.addPropertyChangeListener("beanContext", updates);
        assertThrows(PropertyVetoException.class, () -> child.setBeanContext(target));
        assertNull(child.getBeanContext());
        assertTrue(observed.isEmpty());
        child.removeVetoableChangeListener("beanContext", veto);
        support.setBeanContext(target);
        assertSame(target, child.getBeanContext());
        assertEquals(List.of(target), observed);
        child.removePropertyChangeListener("beanContext", updates);
        support.firePropertyChange("beanContext", target, null);
        assertEquals(1, observed.size());
        support.addVetoableChangeListener("custom", veto);
        assertThrows(PropertyVetoException.class, () -> support.fireVetoableChange("custom", 1, 2));
        support.removeVetoableChangeListener("custom", veto);
        assertDoesNotThrow(() -> support.fireVetoableChange("custom", 1, 2));
    }

    private static class Provider implements BeanContextServiceProvider {
        int references;
        public Object getService(BeanContextServices source, Object user, Class<?> type, Object selector) {
            references++;
            return "value";
        }
        public void releaseService(BeanContextServices source, Object user, Object value) { references--; }
        public Iterator<?> getCurrentServiceSelectors(BeanContextServices source, Class<?> type) {
            return List.of("primary").iterator();
        }
    }

    static class Services extends BeanContextServicesSupport {
        void checkMembership(Object child) {
            assertSame(children.get(child), InvocationEvidence.observed(BCSSChild.class, bcsChildren().next()));
        }
    }

    static class ServiceInfo extends SimpleBeanInfo implements BeanContextServiceProviderBeanInfo {
        public BeanInfo[] getServicesBeanInfo() {
            try {
                return new BeanInfo[]{Introspector.getBeanInfo(String.class)};
            } catch (IntrospectionException ex) {
                throw new AssertionError(ex);
            }
        }
    }

    @Test void metadataSelectsTheServiceAndOutstandingReferencesReceiveRevocation() throws Exception {
        var context = new Services();
        var child = new BeanContextChildSupport();
        context.add(child);
        context.checkMembership(child);
        var provider = new Provider();
        context.addService(String.class, provider);
        BeanContextServiceProviderBeanInfo info = new ServiceInfo();
        var description = info.getServicesBeanInfo()[0];
        var service = description.getBeanDescriptor().getBeanClass();
        var revoked = new ArrayList<BeanContextServiceRevokedEvent>();
        BeanContextServiceRevokedListener listener = new BeanContextServiceRevokedListener() {
            public void serviceRevoked(BeanContextServiceRevokedEvent event) {
                InvocationEvidence.callback();
                revoked.add(event);
            }
        };
        var value = context.getService(child, this, service, "primary", listener);
        assertTrue(service.isInstance(value));
        var empty = Arrays.stream(description.getPropertyDescriptors())
                .filter(p -> p.getName().equals("empty")).findFirst().orElseThrow();
        assertEquals(false, empty.getReadMethod().invoke(value));
        context.revokeService(service, provider, true);
        assertEquals(1, revoked.size());
        assertTrue(revoked.getFirst().isCurrentServiceInvalidNow());
        assertSame(service, revoked.getFirst().getServiceClass());
        assertNull(context.getService(child, this, service, "primary", listener));
    }

    static class Host extends Beans {
        Host() { super(); }
        void attach(BeanContextContainerProxy container, BeanContextChildComponentProxy child) {
            container.getContainer().add(child.getComponent());
        }
    }

    @Test void attachingAChildProxyTransfersItsViewFromTheOldContainer() {
        var first = new java.awt.Panel();
        var second = new java.awt.Panel();
        var view = new java.awt.Canvas();
        BeanContextChildComponentProxy child = () -> view;
        var host = new Host();
        host.attach(() -> first, child);
        assertSame(first, view.getParent());
        host.attach(() -> second, child);
        assertEquals(0, first.getComponentCount());
        assertSame(view, second.getComponent(0));
    }

    @Test
    void registeredServiceIsVisibleUntilRevoked() throws Exception {
        var source = new BeanContextServicesSupport(null, Locale.US, false, true);
        assertSame(source, new BeanContextServicesSupport(source).getBeanContextServicesPeer());
        assertEquals(Locale.US, new BeanContextServicesSupport(null, Locale.US).getLocale());
        assertTrue(new BeanContextServicesSupport(null, Locale.US, true).isDesignTime());
        BeanContextServices services = source;
        BeanContextChild child = new BeanContextChildSupport();
        services.add(child);
        Provider provider = new Provider();
        List<String> observed = new ArrayList<>();
        BeanContextServicesListener listener = new BeanContextServicesListener() {
            public void serviceAvailable(BeanContextServiceAvailableEvent event) {
                InvocationEvidence.callback();
                assertSame(source, event.getSourceAsBeanContextServices());
                assertEquals("primary", event.getCurrentServiceSelectors().next());
                observed.add("available");
            }
            public void serviceRevoked(BeanContextServiceRevokedEvent event) {
                assertSame(source, event.getSourceAsBeanContextServices());
                assertSame(String.class, event.getServiceClass());
                assertTrue(event.isServiceClass(String.class));
                observed.add("revoked");
            }
        };
        services.addBeanContextServicesListener(listener);
        assertTrue(services.addService(String.class, provider));
        assertFalse(services.addService(String.class, provider));
        assertTrue(services.hasService(String.class));
        assertEquals(String.class, services.getCurrentServiceClasses().next());
        assertEquals("primary", services.getCurrentServiceSelectors(String.class).next());
        Object obtained = services.getService(child, this, String.class, "primary", listener);
        assertEquals("value", obtained);
        assertEquals(1, provider.references);
        services.releaseService(child, this, obtained);
        assertEquals(0, provider.references);
        services.revokeService(String.class, provider, true);
        assertFalse(services.hasService(String.class));
        assertEquals(List.of("available", "revoked"), observed);
        services.removeBeanContextServicesListener(listener);
        assertFalse(source.getCurrentServiceClasses().hasNext());
    }
}
