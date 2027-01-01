import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.Reader;
import javax.swing.JEditorPane;
import javax.swing.text.BadLocationException;
import javax.swing.text.ChangedCharSetException;
import javax.swing.text.Document;
import javax.swing.text.html.HTMLDocument;
import javax.swing.text.html.HTMLEditorKit;

public class SwingEditorCharset {
    static final class Kit extends HTMLEditorKit {
        boolean direct;
        int reads;
        public void read(Reader input, Document doc, int offset) throws IOException, BadLocationException {
            reads++;
            int first = input.read();
            if (doc.getProperty("IgnoreCharsetDirective") == null) {
                doc.insertString(0, "discard", null);
                throw new ChangedCharSetException(direct ? "UTF-8" : "text/html; charset=UTF-8", direct);
            }
            System.out.println(first + "/" + doc.getLength() + "/" + offset);
        }
    }
    public static void main(String[] args) throws Exception {
        for (boolean direct : new boolean[]{true, false}) {
            Kit kit = new Kit();
            kit.direct = direct;
            JEditorPane pane = new JEditorPane();
            pane.setEditorKit(kit);
            HTMLDocument doc = (HTMLDocument)kit.createDefaultDocument();
            pane.read(new ByteArrayInputStream("abc".getBytes("UTF-8")), doc);
            System.out.println(pane.getClientProperty("charset") + "/" + kit.reads + "/" + doc.getProperty("IgnoreCharsetDirective"));
        }
    }
}
