// SPDX-License-Identifier: Apache-2.0
package others;

import java.beans.PropertyChangeEvent;
import java.beans.PropertyChangeListener;
import java.util.*;
import javax.accessibility.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class AccessibleChangeTest {
    private static class Relations extends AccessibleRelationSet {
        Relations() { super(); }
        List<AccessibleRelation> entries() { return List.copyOf(relations); }
    }

    private static class States extends AccessibleStateSet {
        List<AccessibleState> entries() { return List.copyOf(states); }
    }

    @Test void repeatedRelationKeysMergeTargetsWhileStatesIgnoreDuplicates() {
        var links = new Relations();
        var label = new AccessibleRelation(AccessibleRelation.LABEL_FOR, "search");
        links.add(label);
        links.add(new AccessibleRelation(AccessibleRelation.LABEL_FOR, "replace"));
        assertEquals(List.of(label), links.entries());
        assertArrayEquals(new Object[]{"search", "replace"}, label.getTarget());
        assertTrue(links.remove(label));
        assertTrue(links.entries().isEmpty());

        var states = new States();
        assertTrue(states.add(AccessibleState.ACTIVE));
        assertFalse(states.add(AccessibleState.ACTIVE));
        states.addAll(new AccessibleState[]{AccessibleState.ENABLED, AccessibleState.ACTIVE});
        assertEquals(List.of(AccessibleState.ACTIVE, AccessibleState.ENABLED), states.entries());
        states.clear();
        assertTrue(states.entries().isEmpty());
    }

    private static class Label extends AccessibleBundle {
        Label(String value) { super(); key = value; }
    }

    private static class Role extends AccessibleRole {
        Role(String name) { super(name); }
    }

    @Test void unknownKeysKeepTheirSpellingInRoleAndBundleDisplays() {
        var key = "others.custom.filter";
        var label = new Label(key);
        assertEquals(key, label.toDisplayString());
        assertEquals(key, label.toString());
        assertEquals(key, new Role(key).toDisplayString(Locale.JAPAN));
        assertEquals(AccessibleRole.PUSH_BUTTON.toDisplayString(Locale.US),
                new Label("pushbutton").toDisplayString(Locale.US));
    }

    private static class Context extends AccessibleContext {
        Context() { super(); }
        public AccessibleRole getAccessibleRole() { return AccessibleRole.LABEL; }
        public AccessibleStateSet getAccessibleStateSet() { return new AccessibleStateSet(); }
        public int getAccessibleIndexInParent() { return 0; }
        public int getAccessibleChildrenCount() { return 0; }
        public Accessible getAccessibleChild(int i) { return null; }
        public Locale getLocale() { return Locale.US; }
        void check(Accessible parent) {
            assertSame(parent, accessibleParent);
            assertEquals("Search", accessibleName);
            assertEquals("Find a file", accessibleDescription);
        }
    }

    private static class Observer extends AccessibilityProvider {
        final Context context;
        final List<PropertyChangeEvent> changes = new ArrayList<>();
        final PropertyChangeListener sink = changes::add;
        Observer(Context context) { super(); this.context = context; }
        public String getName() { return "file-search"; }
        public void activate() { context.addPropertyChangeListener(sink); }
    }

    @Test void providerReceivesOnlyChangesDuringSubscription() {
        var context = new Context();
        Accessible parent = Context::new;
        context.setAccessibleParent(parent);
        context.setAccessibleName("Find");
        var observer = new Observer(context);
        AccessibilityProvider provider = observer;
        if ("file-search".equals(provider.getName())) provider.activate();
        context.setAccessibleName("Search");
        context.setAccessibleName("Search");
        context.setAccessibleDescription("Find a file");
        context.check(parent);
        context.firePropertyChange(AccessibleContext.ACCESSIBLE_STATE_PROPERTY, null, AccessibleState.ACTIVE);
        context.removePropertyChangeListener(observer.sink);
        context.setAccessibleName("Closed");
        assertEquals(List.of(AccessibleContext.ACCESSIBLE_NAME_PROPERTY,
                AccessibleContext.ACCESSIBLE_DESCRIPTION_PROPERTY, AccessibleContext.ACCESSIBLE_STATE_PROPERTY),
                observer.changes.stream().map(PropertyChangeEvent::getPropertyName).toList());
        assertEquals("Find", observer.changes.getFirst().getOldValue());
        assertEquals("Search", observer.changes.getFirst().getNewValue());
        assertSame(AccessibleState.ACTIVE, observer.changes.getLast().getNewValue());
    }
}
