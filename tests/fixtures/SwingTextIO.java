import java.awt.ComponentOrientation;
import java.awt.font.TextAttribute;
import java.io.*;
import javax.swing.*;
import javax.swing.plaf.basic.BasicTextAreaUI;
import javax.swing.text.*;

public class SwingTextIO {
    static class FailingUI extends BasicTextAreaUI {
        public EditorKit getEditorKit(JTextComponent c) {
            return new DefaultEditorKit() {
                public void read(Reader input, Document doc, int pos) throws BadLocationException {
                    throw new BadLocationException("read failed", pos);
                }
                public void write(Writer output, Document doc, int pos, int length) throws BadLocationException {
                    throw new BadLocationException("write failed", pos);
                }
            };
        }
    }
    public static void main(String[] args) throws Exception {
        JTextArea a = new JTextArea("old");
        Object description = new Object();
        Document previous = a.getDocument();
        a.read(new StringReader("A\r\nB"), description);
        System.out.println(a.getDocument() != previous);
        System.out.println(a.getDocument().getProperty(Document.StreamDescriptionProperty) == description);
        System.out.println(a.getText().replace('\n', '|'));
        StringWriter out = new StringWriter();
        a.write(out);
        System.out.println(out.toString().equals("A\r\nB"));
        for (ComponentOrientation orientation : new ComponentOrientation[]{
                ComponentOrientation.RIGHT_TO_LEFT, ComponentOrientation.LEFT_TO_RIGHT}) {
            a.setComponentOrientation(orientation);
            System.out.println(a.getDocument().getProperty(TextAttribute.RUN_DIRECTION));
        }
        previous = a.getDocument();
        a.setUI(new FailingUI());
        try { a.read(new StringReader("X"), null); }
        catch (IOException e) { System.out.println(e.getMessage()); }
        System.out.println(a.getDocument() == previous);
        try { a.write(out); }
        catch (IOException e) { System.out.println(e.getMessage()); }
    }
}
