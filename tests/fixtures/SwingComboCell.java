import java.awt.event.MouseEvent;
import javax.swing.*;
import javax.swing.event.*;

public class SwingComboCell extends DefaultCellEditor implements PopupMenuListener, CellEditorListener {
    final JComboBox<String> box;
    int stopped;
    SwingComboCell(JComboBox<String> b) {
        super(b);
        box = b;
        b.addPopupMenuListener(this);
        addCellEditorListener(this);
    }
    public void editingStopped(ChangeEvent e) { stopped++; }
    public void editingCanceled(ChangeEvent e) { System.out.println("cancel"); }
    public void popupMenuCanceled(PopupMenuEvent e) {}
    public void popupMenuWillBecomeInvisible(PopupMenuEvent e) {}
    public void popupMenuWillBecomeVisible(PopupMenuEvent e) { box.addItem("a"); box.addItem("b"); }
    void showState() { System.out.println(stopped + "/" + getCellEditorValue()); }
    void exercise() {
        System.out.println(box.getClientProperty("JComboBox.isTableCellEditor"));
        System.out.println(shouldSelectCell(null) + "/" + shouldSelectCell(new MouseEvent(box, MouseEvent.MOUSE_DRAGGED, 0, 0, 1, 2, 0, false)));
        box.firePopupMenuWillBecomeVisible();
        showState();
        box.setSelectedIndex(1);
        showState();
        delegate.setValue("missing");
        showState();
        box.setEditable(true);
        delegate.setValue("new");
        showState();
        stopCellEditing();
        showState();
        cancelCellEditing();
    }
    public static void main(String[] args) { new SwingComboCell(new JComboBox<String>()).exercise(); }
}
