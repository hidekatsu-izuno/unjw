import javax.swing.*;
import javax.swing.event.*;

public class SwingEditor extends AbstractCellEditor {
    public Object getCellEditorValue() { return "value"; }
    void state() { System.out.println((changeEvent == null) + "/" + listenerList.getListenerCount()); }
    static class Monitor implements CellEditorListener {
        final String name;
        ChangeEvent previous;
        Monitor(String id) { name = id; }
        void record(String op, ChangeEvent e) {
            System.out.println(name + "/" + op + "/" + (e == previous) + "/" + (e.getSource() instanceof SwingEditor));
            previous = e;
        }
        public void editingCanceled(ChangeEvent e) { record("cancel", e); }
        public void editingStopped(ChangeEvent e) { record("stop", e); }
    }
    public static void main(String[] args) {
        SwingEditor editor = new SwingEditor();
        editor.state();
        CellEditor api = editor;
        System.out.println(api.isCellEditable(null) + "/" + api.shouldSelectCell(null));
        System.out.println(api.stopCellEditing());
        editor.state();
        Monitor a = new Monitor("a"), b = new Monitor("b");
        api.addCellEditorListener(a);
        api.addCellEditorListener(b);
        editor.state();
        System.out.println(editor.getCellEditorListeners()[0] == b);
        api.cancelCellEditing();
        api.stopCellEditing();
        api.removeCellEditorListener(b);
        editor.state();
        api.cancelCellEditing();
        try { throw new UnsupportedLookAndFeelException("unknown theme"); }
        catch (Exception e) { System.out.println(e.getMessage()); }
    }
}
