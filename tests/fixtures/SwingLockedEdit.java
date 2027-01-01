import javax.swing.text.PlainDocument;
import javax.swing.undo.UndoableEdit;
import javax.swing.undo.UndoManager;

public class SwingLockedEdit extends UndoManager {
    static class Doc extends PlainDocument {
        boolean locked() { return getCurrentWriter() == Thread.currentThread(); }
    }
    final Doc document = new Doc();
    boolean fail;
    protected void undoTo(UndoableEdit edit) {
        System.out.println("undo " + document.locked());
        if (fail) throw new IllegalArgumentException();
        super.undoTo(edit);
    }
    protected void redoTo(UndoableEdit edit) {
        System.out.println("redo " + document.locked());
        super.redoTo(edit);
    }
    void check() throws Exception {
        document.addUndoableEditListener(this);
        document.insertString(0, "abc", null);
        undo();
        System.out.println(document.getLength() + "/" + document.locked());
        redo();
        System.out.println(document.getLength() + "/" + document.locked());
        fail = true;
        try { undo(); }
        catch (IllegalArgumentException expected) {
            System.out.println(document.getLength() + "/" + document.locked());
        }
    }
    public static void main(String[] args) throws Exception { new SwingLockedEdit().check(); }
}
