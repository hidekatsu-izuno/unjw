import javax.swing.event.DocumentEvent;
import javax.swing.event.DocumentListener;
import javax.swing.text.*;

public class SwingDocument {
    static class Log implements DocumentListener {
        private final String name;
        Log(String name) { this.name = name; }
        public void insertUpdate(DocumentEvent e) { log(e, DocumentEvent.EventType.INSERT); }
        public void removeUpdate(DocumentEvent e) { log(e, DocumentEvent.EventType.REMOVE); }
        public void changedUpdate(DocumentEvent e) { log(e, DocumentEvent.EventType.CHANGE); }
        private void log(DocumentEvent e, DocumentEvent.EventType expected) {
            System.out.println(name + " " + e.getType() + " " + (e.getType() == expected) +
                " " + e.getOffset() + " " + e.getLength() + " " + e.getDocument().getLength());
        }
    }
    public static void main(String[] args) throws Exception {
        PlainDocument doc = new PlainDocument();
        Document d = doc;
        Log first = new Log("first"), second = new Log("second");
        d.addDocumentListener(first);
        d.addDocumentListener(second);
        d.insertString(0, "a\ud83d\ude03\nb", null);
        d.insertString(1, "X", null);
        d.removeDocumentListener(first);
        System.out.println(doc.getDocumentListeners().length);
        doc.replace(1, 1, "yz", null);
        d.remove(3, 2);
        System.out.println(d.getText(0, d.getLength()));
        System.out.println((int)d.getText(d.getLength(), 1).charAt(0));
        d.insertString(100, "", null);
        d.insertString(-1, null, null);
        d.remove(-1, 0);
        d.putProperty("filterNewlines", Boolean.TRUE);
        d.insertString(1, "b\nc", null);
        d.putProperty("filterNewlines", null);
        System.out.println(d.getProperty("filterNewlines"));
        Segment s = new Segment();
        d.getText(0, 4, s);
        System.out.println(s + " " + s.length() + " " + s.charAt(2));
        d.render(() -> System.out.println("render " + d.getLength()));
        try { d.insertString(100,"x",null); }
        catch (BadLocationException e) { System.out.println("insert " + e.offsetRequested()); }
        try { d.remove(-1, 1); }
        catch (BadLocationException e) { System.out.println("remove " + e.offsetRequested()); }
        try { d.getText(-1, 1); }
        catch (BadLocationException e) { System.out.println("read " + e.offsetRequested()); }
        try { d.getText(0, -2); }
        catch (BadLocationException e) { System.out.println("length " + e.offsetRequested()); }
    }
}
