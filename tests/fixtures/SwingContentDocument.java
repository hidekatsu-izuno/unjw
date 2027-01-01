import javax.swing.text.*;
import javax.swing.undo.*;

public class SwingContentDocument {
    static class Access extends PlainDocument {
        Access() { super(); }
        Access(Content content) { super(content); }
        Content storage() { return getContent(); }
    }
    static class Measured extends GapContent {
        int inserted, removed;
        public UndoableEdit insertString(int where, String text) throws BadLocationException {
            inserted++;
            return super.insertString(where, text);
        }
        public UndoableEdit remove(int where, int length) throws BadLocationException {
            removed++;
            return super.remove(where, length);
        }
    }
    static void dump(Access doc, Position p) throws BadLocationException {
        String text = doc.getText(0, doc.getLength());
        String stored = doc.storage().getString(0, doc.storage().length() - 1);
        System.out.println(text + "/" + text.equals(stored) + "/" + p.getOffset());
    }
    public static void main(String[] args) throws Exception {
        Access defaultDoc = new Access();
        System.out.println(defaultDoc.storage().getClass().getName());
        defaultDoc.insertString(0, "abcd", null);
        defaultDoc.insertString(1, "xy", null);
        Segment segment = new Segment();
        segment.setPartialReturn(true);
        defaultDoc.getText(0, 6, segment);
        System.out.println(segment + "/" + segment.count);
        Measured content = new Measured();
        Access doc = new Access(content);
        System.out.println(doc.storage() == content);
        doc.insertString(0, "abcdef", null);
        Position p = doc.createPosition(3);
        UndoManager manager = new UndoManager();
        doc.addUndoableEditListener(manager);
        doc.remove(1, 4);
        dump(doc, p);
        manager.undo();
        dump(doc, p);
        manager.redo();
        dump(doc, p);
        manager.undo();
        doc.insertString(0, "z", null);
        dump(doc, p);
        System.out.println(content.inserted + "/" + content.removed);
        content.insertString(0, "!");
        dump(doc, p);
        doc.insertString(0, ">", null);
        dump(doc, p);
    }
}
