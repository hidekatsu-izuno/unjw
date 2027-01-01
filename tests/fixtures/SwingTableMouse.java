import java.awt.*;
import java.awt.event.*;
import java.util.EventObject;
import javax.swing.*;
import javax.swing.event.MouseInputListener;
import javax.swing.plaf.basic.BasicTableUI;
import javax.swing.table.*;

public class SwingTableMouse {
    static class UI extends BasicTableUI {
        MouseInputListener handler() { return mouseInputListener; }
        FocusListener focusHandler() { return focusListener; }
        boolean usesKeyBindings() { return keyListener == null; }
    }
    static class Editor extends AbstractCellEditor implements TableCellEditor {
        final JPanel component = new JPanel();
        public Object getCellEditorValue() { return "edit"; }
        public Component getTableCellEditorComponent(JTable t, Object value, boolean selected, int row, int col) {
            System.out.println("edit/" + row + "/" + col);
            return component;
        }
        public boolean shouldSelectCell(EventObject e) {
            System.out.println("select/" + (e instanceof MouseEvent));
            return false;
        }
        public boolean stopCellEditing() {
            System.out.println("veto");
            return false;
        }
    }
    static MouseEvent event(JTable t, int id, int x, int y, int button) {
        int flags = id == MouseEvent.MOUSE_RELEASED ? 0 : InputEvent.BUTTON1_DOWN_MASK;
        return new MouseEvent(t, id, 123L, flags, x, y, 1, false, button);
    }
    static void report(JTable t) {
        System.out.println(t.isEditing() + "/" + t.getSelectedRow() + "/" +
                t.getSelectionModel().getValueIsAdjusting() + "/" +
                t.getColumnModel().getSelectionModel().getValueIsAdjusting());
    }
    static boolean registered(JTable t, MouseInputListener h) {
        for (MouseListener listener : t.getMouseListeners()) {
            if (listener == h) {
                for (MouseMotionListener m : t.getMouseMotionListeners()) if (m == h) return true;
            }
        }
        return false;
    }
    static boolean hasFocusHandler(JTable t, FocusListener h) {
        for (FocusListener l : t.getFocusListeners()) if (l == h) return true;
        return false;
    }
    public static void main(String[] args) {
        JTable t = new JTable(3, 2);
        t.setSize(150, 48);
        UI ui = new UI();
        t.setUI(ui);
        MouseInputListener h = ui.handler();
        FocusListener focus = ui.focusHandler();
        System.out.println(hasFocusHandler(t, focus) + "/" + ui.usesKeyBindings());
        System.out.println(registered(t, h));
        MouseEvent press = event(t, MouseEvent.MOUSE_PRESSED, 82, 19, 1);
        MouseEvent release = event(t, MouseEvent.MOUSE_RELEASED, 82, 19, 1);
        t.setEnabled(false);
        h.mousePressed(press);
        report(t);
        t.setEnabled(true);
        MouseEvent consumed = event(t, MouseEvent.MOUSE_PRESSED, 82, 19, 1);
        consumed.consume();
        h.mousePressed(consumed);
        report(t);
        h.mousePressed(event(t, MouseEvent.MOUSE_PRESSED, 10, 60, 1));
        report(t);
        h.mouseReleased(release);
        report(t);
        t.setDefaultEditor(Object.class, new Editor());
        h.mousePressed(press);
        report(t);
        h.mouseDragged(event(t, MouseEvent.MOUSE_DRAGGED, 12, 36, 0));
        h.mouseReleased(release);
        report(t);
        h.mousePressed(press);
        report(t);
        t.removeEditor();
        t.setUI(new BasicTableUI());
        System.out.println(registered(t, h) + "/" + hasFocusHandler(t, focus));
    }
}
