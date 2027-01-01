import java.awt.*;
import java.awt.event.*;
import java.util.EventObject;
import javax.swing.*;
import javax.swing.plaf.basic.BasicTreeUI;
import javax.swing.tree.*;

public class SwingTreeMouseEdit {
    static class UI extends BasicTreeUI {
        MouseListener mouse() { return new MouseHandler(); }
        protected boolean isToggleSelectionEvent(MouseEvent event) { return event.isControlDown(); }
    }
    static class Editor extends AbstractCellEditor implements TreeCellEditor {
        MouseEvent expected;
        public Object getCellEditorValue() { return "saved"; }
        public boolean isCellEditable(EventObject event) {
            System.out.println("editable/" + (expected == event));
            return event == null || ((MouseEvent)event).getClickCount() >= 2;
        }
        public boolean shouldSelectCell(EventObject event) {
            System.out.println("select/" + (expected == event));
            return true;
        }
        public Component getTreeCellEditorComponent(JTree tree, Object value, boolean selected,
                boolean expanded, boolean leaf, int row) {
            System.out.println("edit/" + value + "/" + row);
            return new JLabel("cell");
        }
    }
    static void click(JTree t, Editor editor, MouseListener mouse, int row, int count) {
        Rectangle bounds = t.getRowBounds(row);
        editor.expected = new MouseEvent(t, MouseEvent.MOUSE_PRESSED, 1L, 0,
                bounds.x + 1, bounds.y + 3, count, false, MouseEvent.BUTTON1);
        mouse.mousePressed(editor.expected);
        System.out.println(t.isEditing() + "/" + t.getLeadSelectionRow() + "/" + t.getRowCount());
    }
    public static void main(String[] args) {
        JTree t = new JTree();
        UI ui = new UI();
        t.setUI(ui);
        t.setSize(120, 120);
        t.setRowHeight(20);
        Editor editor = new Editor();
        t.setCellEditor(editor);
        t.setEditable(true);
        MouseListener mouse = ui.mouse();
        click(t, editor, mouse, 1, 1);
        click(t, editor, mouse, 1, 2);
        System.out.println(t.stopEditing() + "/" + t.getPathForRow(1).getLastPathComponent());
        editor.expected = null;
        t.startEditingAtPath(t.getPathForRow(2));
        System.out.println(t.isEditing());
        t.cancelEditing();
    }
}
