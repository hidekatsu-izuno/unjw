// SPDX-License-Identifier: Apache-2.0

package others;

import java.awt.Dimension;
import java.awt.Point;
import java.awt.event.KeyEvent;
import java.awt.image.BufferedImage;
import java.util.concurrent.atomic.AtomicReference;
import javax.accessibility.*;
import javax.swing.*;
import javax.swing.table.DefaultTableModel;
import javax.swing.text.SimpleAttributeSet;
import javax.swing.text.StyleConstants;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class AccessibilityViewTest {
    @Test
    void tableSelectionAndIndexMappingFollowTheModel() throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            JTable view = new JTable(3, 2);
            view.setCellSelectionEnabled(true);
            view.changeSelection(1, 1, false, false);
            AccessibleTable table = view.getAccessibleContext().getAccessibleTable();
            assertEquals(3, table.getAccessibleRowCount());
            assertEquals(2, table.getAccessibleColumnCount());
            assertNotNull(table.getAccessibleAt(1, 1));
            assertEquals(1, table.getAccessibleRowExtentAt(1, 1));
            assertEquals(1, table.getAccessibleColumnExtentAt(1, 1));
            assertTrue(table.isAccessibleSelected(1, 1));
            assertFalse(table.isAccessibleSelected(0, 1));
            assertTrue(table.isAccessibleRowSelected(1));
            assertTrue(table.isAccessibleColumnSelected(1));
            assertArrayEquals(new int[]{1}, table.getSelectedAccessibleRows());
            assertArrayEquals(new int[]{1}, table.getSelectedAccessibleColumns());
            AccessibleExtendedTable extended = assertInstanceOf(AccessibleExtendedTable.class, table);
            assertEquals(3, extended.getAccessibleIndex(1, 1));
            assertEquals(1, extended.getAccessibleColumn(3));
            assertEquals(1, extended.getAccessibleRow(3));
        });
    }

    @Test
    void descriptionsAndTableChangesAreVisibleToAssistiveTechnology() throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            DefaultTableModel model = new DefaultTableModel(2, 3);
            JTable view = new JTable(model);
            AccessibleContext context = view.getAccessibleContext();
            AccessibleTable table = context.getAccessibleTable();
            JLabel label = new JLabel("caption");
            JLabel description = new JLabel("summary");
            table.setAccessibleCaption(label);
            table.setAccessibleSummary(description);
            table.setAccessibleRowDescription(0, label);
            table.setAccessibleColumnDescription(1, description);
            assertSame(label, table.getAccessibleCaption());
            assertSame(description, table.getAccessibleSummary());
            assertSame(label, table.getAccessibleRowDescription(0));
            assertSame(description, table.getAccessibleColumnDescription(1));
            var change = new AtomicReference<AccessibleTableModelChange>();
            context.addPropertyChangeListener(event -> {
                if (event.getNewValue() instanceof AccessibleTableModelChange update) change.set(update);
            });
            model.setValueAt("updated", 1, 2);
            AccessibleTableModelChange update = change.get();
            assertNotNull(update);
            assertEquals(AccessibleTableModelChange.UPDATE, update.getType());
            assertEquals(1, update.getFirstRow());
            assertEquals(1, update.getLastRow());
            assertEquals(2, update.getFirstColumn());
            assertEquals(2, update.getLastColumn());
        });
    }

    @Test
    void editingTheAccessibleViewUpdatesTheDocument() throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            JTextPane view = new JTextPane();
            AccessibleEditableText text = view.getAccessibleContext().getAccessibleEditableText();
            text.setTextContents("abcd");
            text.insertTextAtIndex(2, "XY");
            assertEquals("abXYcd", view.getText());
            assertEquals("XY", text.getTextRange(2, 4));
            text.delete(2, 4);
            assertEquals("abcd", view.getText());
            text.replaceText(1, 3, "42");
            assertEquals("a42d", view.getText());
            text.selectText(1, 3);
            assertEquals("42", view.getSelectedText());
            SimpleAttributeSet style = new SimpleAttributeSet();
            StyleConstants.setBold(style, true);
            text.setAttributes(1, 3, style);
            assertTrue(StyleConstants.isBold(text.getCharacterAttribute(1)));
            assertFalse(StyleConstants.isBold(text.getCharacterAttribute(0)));
        });
    }

    @Test
    void iconAndButtonPropertiesAreSharedWithTheAccessibleComponent() throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            var image = new BufferedImage(12, 8, BufferedImage.TYPE_INT_RGB);
            JButton button = new JButton(new ImageIcon(image));
            button.setToolTipText("Save");
            button.setMnemonic(KeyEvent.VK_S);
            button.setBorder(BorderFactory.createTitledBorder("File"));
            AccessibleContext context = button.getAccessibleContext();
            AccessibleIcon icon = context.getAccessibleIcon()[0];
            assertEquals(12, icon.getAccessibleIconWidth());
            assertEquals(8, icon.getAccessibleIconHeight());
            icon.setAccessibleIconDescription("disk");
            assertEquals("disk", icon.getAccessibleIconDescription());
            assertEquals("disk", ((ImageIcon) button.getIcon()).getDescription());
            AccessibleComponent component = context.getAccessibleComponent();
            component.setSize(new Dimension(90, 30));
            component.setLocation(new Point(5, 10));
            assertEquals(new Dimension(90, 30), button.getSize());
            assertEquals(new Point(5, 10), button.getLocation());
            AccessibleExtendedComponent extended = assertInstanceOf(AccessibleExtendedComponent.class, component);
            assertEquals("Save", extended.getToolTipText());
            assertEquals("File", extended.getTitledBorderText());
            AccessibleKeyBinding keys = extended.getAccessibleKeyBinding();
            assertEquals(1, keys.getAccessibleKeyBindingCount());
            assertEquals(KeyEvent.VK_S, ((KeyStroke) keys.getAccessibleKeyBinding(0)).getKeyCode());
            component.setEnabled(false);
            component.setVisible(false);
            assertFalse(button.isEnabled());
            assertFalse(button.isVisible());
        });
    }

    @Test
    void relationSetsMergeTargetsForMatchingKeys() {
        Object first = new Object();
        Object second = new Object();
        AccessibleRelation a = new AccessibleRelation(AccessibleRelation.LABEL_FOR);
        a.setTarget(first);
        AccessibleRelation b = new AccessibleRelation(a.getKey());
        b.setTarget(new Object[]{second});
        AccessibleRelationSet relations = new AccessibleRelationSet(new AccessibleRelation[]{a});
        relations.addAll(new AccessibleRelation[]{b});
        assertEquals(1, relations.size());
        assertArrayEquals(new Object[]{first, second}, relations.get(a.getKey()).getTarget());
        assertFalse(relations.toString().isEmpty());
        relations.clear();
        assertEquals(0, relations.size());
        AccessibleStateSet states = new AccessibleStateSet();
        states.addAll(new AccessibleState[]{AccessibleState.ENABLED, AccessibleState.ENABLED});
        assertEquals(1, states.toArray().length);
    }
}
