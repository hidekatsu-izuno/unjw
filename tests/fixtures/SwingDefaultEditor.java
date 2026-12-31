import java.awt.event.MouseEvent;
import javax.swing.*;
import javax.swing.event.*;

public class SwingDefaultEditor extends DefaultCellEditor implements CellEditorListener {
    SwingDefaultEditor(JTextField field) { super(field); addCellEditorListener(this); }
    SwingDefaultEditor(JCheckBox box) { super(box); addCellEditorListener(this); }
    public void editingCanceled(ChangeEvent e) { System.out.println("cancel/" + (e.getSource() == this)); }
    public void editingStopped(ChangeEvent e) { System.out.println("stop/" + getCellEditorValue()); }
    void inspect() {
        MouseEvent click = new MouseEvent(editorComponent, MouseEvent.MOUSE_PRESSED, 0, 0, 1, 1, 1, false);
        System.out.println((getComponent() == editorComponent) + "/" + getClickCountToStart() + "/" + isCellEditable(click) + "/" + isCellEditable(null));
        setClickCountToStart(1);
        System.out.println(isCellEditable(click) + "/" + shouldSelectCell(click) + "/" + delegate.startCellEditing(click));
        for (Object v : new Object[]{null, "true", "TRUE", Boolean.TRUE, Boolean.FALSE, "x"}) {
            delegate.setValue(v);
            System.out.println("value/" + getCellEditorValue());
        }
    }
    public static void main(String[] args) {
        JTextField field = new JTextField();
        SwingDefaultEditor text = new SwingDefaultEditor(field);
        text.inspect();
        field.setText("edited");
        field.postActionEvent();
        text.cancelCellEditing();
        JCheckBox box = new JCheckBox();
        SwingDefaultEditor check = new SwingDefaultEditor(box);
        check.inspect();
        System.out.println(box.isRequestFocusEnabled());
        box.doClick(0);
        System.out.println(check.stopCellEditing());
    }
}
