import javax.swing.event.*;
import javax.swing.text.*;

public class SwingDocumentListeners extends PlainDocument implements DocumentListener, UndoableEditListener {
    public void insertUpdate(DocumentEvent e) { System.out.println("insert " + e.getLength()); }
    public void removeUpdate(DocumentEvent e) { System.out.println("remove " + e.getLength()); }
    public void changedUpdate(DocumentEvent e) { System.out.println("change"); }
    public void undoableEditHappened(UndoableEditEvent e) { System.out.println("undo " + e.getEdit().canUndo()); }
    void test() throws Exception {
        addDocumentListener(this);
        listenerList.add(UndoableEditListener.class,this);
        System.out.println(listenerList.getListenerCount() + "/" + getUndoableEditListeners().length);
        insertString(0,"abc",null);
        listenerList.remove(DocumentListener.class,this);
        System.out.println(getDocumentListeners().length + "/" + getListeners(UndoableEditListener.class).length);
        remove(0,1);
        removeUndoableEditListener(this);
        listenerList.add(DocumentListener.class,this);
        remove(0,1);
        System.out.println(getListeners(CaretListener.class).length);
    }
    public static void main(String[] args) throws Exception { new SwingDocumentListeners().test(); }
}
