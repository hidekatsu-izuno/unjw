import javax.swing.undo.*;

public class SwingUndoHooks extends UndoManager {
    int trims;
    protected void trimForLimit() { trims++; super.trimForLimit(); }
    protected void undoTo(UndoableEdit edit) {
        System.out.println("undo " + edits.indexOf(edit));
        super.undoTo(edit);
    }
    protected void redoTo(UndoableEdit edit) {
        System.out.println("redo " + edits.indexOf(edit));
        super.redoTo(edit);
    }
    void test() {
        for (int i = 0; i < 6; i++) addEdit(new AbstractUndoableEdit());
        undo(); undo(); undo();
        setLimit(3);
        System.out.println(edits.size() + "/" + edits.indexOf(editToBeUndone()) + "/" + trims);
        System.out.println(toString().endsWith("limit: 3 indexOfNextAdd: 2"));
        redo();
        trimEdits(1,2);
        System.out.println(edits.size() + "/" + canRedo());
        undo();
        addEdit(new AbstractUndoableEdit());
        System.out.println(edits.size() + "/" + canRedo());
        end();
        System.out.println(addEdit(new AbstractUndoableEdit()));
        System.out.println(new AbstractUndoableEdit().toString().endsWith("hasBeenDone: true alive: true"));
        System.out.println(new CompoundEdit().toString().endsWith("inProgress: true edits: []"));
        System.out.println(new UndoableEditSupport().toString().endsWith("updateLevel: 0 listeners: [] compoundEdit: null"));
    }
    public static void main(String[] args) { new SwingUndoHooks().test(); }
}
