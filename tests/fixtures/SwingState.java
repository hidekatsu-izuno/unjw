import java.util.Hashtable;
import javax.swing.undo.*;
import javax.swing.event.*;

public class SwingState implements StateEditable {
    int value = 1;
    public void storeState(Hashtable<Object,Object> m) {
        m.put("value", value);
        m.put("same", "fixed");
    }
    public void restoreState(Hashtable<?,?> m) {
        value = (Integer)m.get("value");
        System.out.println("restore " + value + " " + m.size() + " " + m.containsKey("same"));
    }
    StateEdit change(int n) {
        StateEdit edit = new StateEdit(this,"change");
        value = n;
        edit.end();
        return edit;
    }
    public static void main(String[] args) {
        SwingState model = new SwingState();
        UndoableEditSupport support = new UndoableEditSupport(model);
        UndoManager history = new UndoManager();
        UndoableEditListener first = e -> System.out.println("first " + (e.getSource() == model) + " " + e.getEdit().getPresentationName());
        support.addUndoableEditListener(first);
        support.addUndoableEditListener(history);
        support.addUndoableEditListener(e -> System.out.println("last " + history.canUndo()));
        support.postEdit(model.change(2));
        support.beginUpdate();
        support.postEdit(model.change(3));
        support.beginUpdate();
        support.postEdit(model.change(4));
        System.out.println(support.getUpdateLevel());
        support.endUpdate();
        support.endUpdate();
        support.removeUndoableEditListener(first);
        System.out.println(support.getUndoableEditListeners().length + " " + support.getUpdateLevel());
        history.undo();
        history.undo();
        history.redo();
        history.redo();
        UndoableEditSupport own = new UndoableEditSupport();
        own.addUndoableEditListener(e -> System.out.println(e.getSource() == own));
        own.postEdit(new AbstractUndoableEdit());
    }
}
