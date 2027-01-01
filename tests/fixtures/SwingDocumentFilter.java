import javax.swing.text.*;
import javax.swing.undo.UndoManager;

public class SwingDocumentFilter extends DocumentFilter {
    private final PlainDocument doc = new PlainDocument();
    private FilterBypass first;

    private void log(FilterBypass fb, String edit) {
        if (first == null) first = fb;
        System.out.println(edit + " " + (fb == first) + " " + (fb.getDocument() == doc)
            + " " + (doc.getDocumentFilter() == this));
    }
    public void insertString(FilterBypass fb, int offset, String s, AttributeSet attrs)
            throws BadLocationException {
        log(fb, "insert " + offset + " " + s);
        if (offset >= 0) super.insertString(fb, offset, "[" + s + "]", attrs);
    }
    public void replace(FilterBypass fb, int offset, int length, String s, AttributeSet attrs)
            throws BadLocationException {
        log(fb, "replace " + offset + " " + length + " " + s);
        if (offset < 0) return;
        super.replace(fb, offset, length, s, attrs);
        fb.insertString(offset, "+", attrs);
    }
    public void remove(FilterBypass fb, int offset, int length) throws BadLocationException {
        log(fb, "remove " + offset + " " + length);
        if (length > 0) super.remove(fb, offset, length);
    }
    public static void main(String[] args) throws Exception {
        SwingDocumentFilter filter = new SwingDocumentFilter();
        PlainDocument doc = filter.doc;
        System.out.println(doc.getDocumentFilter() == null);
        doc.setDocumentFilter(filter);
        UndoManager history = new UndoManager();
        doc.addUndoableEditListener(history);
        doc.insertString(0, "hello", null);
        history.undo();
        System.out.println(doc.getLength());
        history.redo();
        doc.replace(1, 5, "ho", null);
        doc.insertString(99, null, null);
        doc.insertString(-1, "ignore", null);
        doc.replace(-1, 2, null, null);
        doc.replace(0, 0, "", null);
        doc.remove(99, 0);
        try { doc.insertString(99, "invalid", null); }
        catch (BadLocationException e) { System.out.println(e.offsetRequested()); }
        doc.setDocumentFilter(null);
        doc.insertString(0, ":", null);
        doc.setDocumentFilter(filter);
        doc.remove(2, 1);
        System.out.println(doc.getText(0, doc.getLength()));
    }
}
