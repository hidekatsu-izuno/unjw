import java.awt.Component;
import java.awt.event.KeyEvent;
import java.util.EventObject;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTableKeyBinding extends JTable {
    static class Input extends JComponent {
        int focused;
        protected boolean processKeyBinding(KeyStroke key, KeyEvent event, int condition, boolean pressed) {
            System.out.println("editor " + event.getKeyCode() + "/" + condition + "/" + pressed);
            return pressed;
        }
        public void requestFocus() { focused++; }
    }
    static class Header extends JTableHeader {
        boolean settings() {
            setResizingAllowed(false);
            setDraggedDistance(8);
            return paramString().contains(",draggedDistance=8,reorderingAllowed=true,resizingAllowed=false,updateTableInRealTime=true");
        }
    }
    Input input = new Input();
    boolean started;
    SwingTableKeyBinding() { super(3, 2); }
    public boolean isFocusOwner() { return true; }
    public Component getEditorComponent() { return started ? input : null; }
    public boolean editCellAt(int row, int col, EventObject event) {
        System.out.println("start " + row + "/" + col);
        started = true;
        return true;
    }
    void key(int code) {
        KeyEvent e = new KeyEvent(this, KeyEvent.KEY_PRESSED, 0, 0, code, KeyEvent.CHAR_UNDEFINED);
        System.out.println(processKeyBinding(KeyStroke.getKeyStroke(code, 0), e, WHEN_ANCESTOR_OF_FOCUSED_COMPONENT, true));
    }
    public static void main(String[] args) {
        SwingTableKeyBinding table = new SwingTableKeyBinding();
        table.changeSelection(2, 1, false, false);
        table.key(KeyEvent.VK_SHIFT);
        table.putClientProperty("JTable.autoStartsEdit", Boolean.FALSE);
        table.key(KeyEvent.VK_G);
        table.putClientProperty("JTable.autoStartsEdit", null);
        table.key(KeyEvent.VK_G);
        table.setSurrendersFocusOnKeystroke(true);
        table.key(KeyEvent.VK_J);
        System.out.println(table.input.focused);
        table.setAutoResizeMode(JTable.AUTO_RESIZE_LAST_COLUMN);
        System.out.println(table.paramString().contains(",autoResizeMode=AUTO_RESIZE_LAST_COLUMN,"));
        System.out.println(new Header().settings());
    }
}
