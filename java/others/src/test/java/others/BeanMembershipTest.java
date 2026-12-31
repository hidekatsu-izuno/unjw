// SPDX-License-Identifier: Apache-2.0
package others;

import java.beans.*;
import java.beans.beancontext.*;
import java.io.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"removal", "deprecation", "unchecked"})
class BeanMembershipTest {
    private static class Membership extends BeanContextSupport {
        transient int initialized, entries, added, removed, restored;
        protected synchronized void initialize() {
            super.initialize();
            initialized++;
        }
        protected BCSChild createBCSChild(Object child, Object peer) {
            entries++;
            return super.createBCSChild(child, peer);
        }
        protected void childJustAddedHook(Object child, BCSChild entry) {
            super.childJustAddedHook(child, entry);
            added++;
        }
        protected void childJustRemovedHook(Object child, BCSChild entry) {
            super.childJustRemovedHook(child, entry);
            removed++;
        }
        protected void childDeserializedHook(Object child, BCSChild entry) {
            super.childDeserializedHook(child, entry);
            restored++;
        }
        protected void bcsPreSerializationHook(ObjectOutputStream output) throws IOException {
            super.bcsPreSerializationHook(output);
            output.writeUTF("membership");
        }
        protected void bcsPreDeserializationHook(ObjectInputStream input) throws IOException, ClassNotFoundException {
            super.bcsPreDeserializationHook(input);
            assertEquals("membership", input.readUTF());
        }
    }

    @Test void onlySerializableChildrenReturnAndTheirParentIsTheCopy() throws Exception {
        var context = new Membership();
        context.add(new BeanContextChildSupport());
        context.add(new Object());
        assertEquals(2, context.entries);
        assertEquals(2, context.added);
        var data = new ByteArrayOutputStream();
        try (var output = new ObjectOutputStream(data)) { output.writeObject(context); }
        try (var input = new ObjectInputStream(new ByteArrayInputStream(data.toByteArray()))) {
            var copy = (Membership) input.readObject();
            assertEquals(1, copy.initialized);
            assertEquals(1, copy.restored);
            assertEquals(1, copy.size());
            var child = (BeanContextChild) copy.iterator().next();
            assertSame(copy, child.getBeanContext());
            assertTrue(copy.remove(child));
            assertEquals(1, copy.removed);
            assertNull(child.getBeanContext());
            assertEquals(2, context.size());
        }
    }

    @Test void removingProxyPeerRemovesThePairAndDetachedListenersStaySilent() {
        var context = new Membership();
        var child = new BeanContextChildSupport();
        BeanContextProxy proxy = () -> child;
        var observed = new ArrayList<Integer>();
        BeanContextMembershipListener listener = new BeanContextMembershipListener() {
            public void childrenAdded(BeanContextMembershipEvent event) { observed.add(event.size()); }
            public void childrenRemoved(BeanContextMembershipEvent event) { observed.add(-event.size()); }
        };
        context.addBeanContextMembershipListener(listener);
        assertTrue(context.add(proxy));
        assertTrue(context.contains(proxy.getBeanContextProxy()));
        assertSame(context, child.getBeanContext());
        assertTrue(context.remove(child));
        assertFalse(context.contains(proxy));
        assertTrue(context.isEmpty());
        assertEquals(List.of(2, -2), observed);
        context.removeBeanContextMembershipListener(listener);
        context.add(proxy);
        assertEquals(2, context.size());
        assertEquals(List.of(2, -2), observed);
    }

    @Test void instantiatedChildMovesWhenItsContextChanges() throws Exception {
        var source = new Membership();
        var target = new Membership();
        var child = (BeanContextChild) source.instantiateChild(BeanContextChildSupport.class.getName());
        assertSame(source, child.getBeanContext());
        assertTrue(source.contains(child));
        target.add(child);
        assertSame(target, child.getBeanContext());
        assertFalse(source.contains(child));
        assertTrue(target.contains(child));
        assertEquals(1, source.removed);
    }

    @Test void contextPropagatesGuiPermissionAndReportsDesignModeChanges() {
        var context = new Membership();
        var events = new ArrayList<Object>();
        context.addPropertyChangeListener("designMode", event -> events.add(event.getNewValue()));
        DesignMode design = context;
        design.setDesignTime(true);
        assertTrue(design.isDesignTime());
        design.setDesignTime(true);
        design.setDesignTime(false);
        assertEquals(List.of(true, false), events);
        Visibility child = new Visibility() {
            boolean allowed;
            public boolean needsGui() { return true; }
            public void dontUseGui() { allowed = false; }
            public void okToUseGui() { allowed = true; }
            public boolean avoidingGui() { return !allowed; }
        };
        context.add(child);
        Visibility parent = context;
        assertTrue(parent.needsGui());
        parent.dontUseGui();
        assertTrue(parent.avoidingGui());
        assertTrue(child.avoidingGui());
        parent.okToUseGui();
        assertFalse(child.avoidingGui());
        assertFalse(parent.avoidingGui());
    }
}
