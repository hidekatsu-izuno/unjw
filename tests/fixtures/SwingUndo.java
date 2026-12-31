import javax.swing.event.*;
import javax.swing.text.*;
import javax.swing.undo.*;

public class SwingUndo {
    static void show(PlainDocument doc, UndoManager history) throws Exception {
        System.out.println(history.getUndoPresentationName() + "/" +
            history.getRedoPresentationName() + "/" + history.getUndoOrRedoPresentationName());
        System.out.println(doc.getText(0, doc.getLength()) + "/" +
            doc.getDefaultRootElement().getElementCount() + "/" +
            history.canUndo() + "/" + history.canRedo() + "/" + history.canUndoOrRedo());
    }
    public static void main(String[] args) throws Exception {
        PlainDocument doc = new PlainDocument();
        UndoManager history = new UndoManager();
        Document model = doc;
        model.addUndoableEditListener(history);
        model.addDocumentListener(new DocumentListener() {
            public void changedUpdate(DocumentEvent e) { throw new AssertionError(); }
            public void insertUpdate(DocumentEvent e) { log(e); }
            public void removeUpdate(DocumentEvent e) { log(e); }
            void log(DocumentEvent e) {
                System.out.println(e.getType() + " " + e.getOffset() + " " + e.getLength() +
                    " " + e.getDocument().getLength());
            }
        });
        UndoableEditListener observer = e -> System.out.println("edit " + (e.getSource() == doc)
                + " " + e.getEdit().canUndo() + " " + e.getEdit().isSignificant());
        doc.addUndoableEditListener(observer);
        System.out.println(doc.getUndoableEditListeners().length + " " +
                doc.getListeners(UndoableEditListener.class).length + " " + history.getLimit());
        show(doc,history);
        try {history.undo();} catch(CannotUndoException e) {System.out.println("no undo");}
        doc.insertString(0,"a\n\ud83d\ude03z",null);
        doc.remove(1,3);
        show(doc,history);
        history.undo();
        show(doc,history);
        history.undo();
        show(doc,history);
        history.redo();
        show(doc,history);
        history.undoOrRedo();
        show(doc,history);
        history.undoOrRedo();
        doc.insertString(0,"x",null);
        show(doc,history);
        try {history.redo();} catch(CannotRedoException e) {System.out.println("no redo");}
        doc.removeUndoableEditListener(observer);
        history.setLimit(1);
        history.undo();
        show(doc,history);
        history.discardAllEdits();
        show(doc,history);
        model.removeUndoableEditListener(history);
        doc.insertString(0,"untracked",null);
        show(doc,history);
    }
}
