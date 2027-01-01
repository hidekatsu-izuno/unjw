import javax.swing.text.*;

public class SwingFilterBypass extends DocumentFilter.FilterBypass {
    private final PlainDocument doc = new PlainDocument();
    private final AttributeSet attrs = new SimpleAttributeSet();

    public Document getDocument() { return doc; }
    public void insertString(int offset, String s, AttributeSet a) throws BadLocationException {
        System.out.println("insert " + (a == attrs));
        doc.insertString(offset, s, a);
    }
    public void remove(int offset, int length) throws BadLocationException {
        System.out.println("remove " + length);
        doc.remove(offset, length);
    }
    public void replace(int offset, int length, String s, AttributeSet a) throws BadLocationException {
        System.out.println("replace " + length + " " + (a == attrs));
        doc.replace(offset, length, s, a);
    }
    public static void main(String[] args) throws Exception {
        DocumentFilter f = new DocumentFilter();
        SwingFilterBypass fb = new SwingFilterBypass();
        f.insertString(fb, 0, "abc", fb.attrs);
        f.replace(fb, 1, 1, "xy", fb.attrs);
        f.remove(fb, 2, 1);
        Document d = fb.getDocument();
        System.out.println(d.getText(0, d.getLength()));
    }
}
