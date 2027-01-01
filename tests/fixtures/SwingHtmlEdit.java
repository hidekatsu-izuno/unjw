import java.io.StringReader;
import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingHtmlEdit {
    static void edit(HTMLDocument doc, Element target, String fragment, int op) throws Exception {
        switch (op) {
            case 0: doc.setInnerHTML(target, fragment); break;
            case 1: doc.setOuterHTML(target, fragment); break;
            case 2: doc.insertAfterStart(target, fragment); break;
            case 3: doc.insertBeforeEnd(target, fragment); break;
            case 4: doc.insertBeforeStart(target, fragment); break;
            case 5: doc.insertAfterEnd(target, fragment); break;
        }
    }
    static String range(Element e) {
        return e == null ? "absent" : e.getName() + "[" + e.getStartOffset() + "," + e.getEndOffset() + "]";
    }
    public static void main(String[] args) throws Exception {
        HTMLEditorKit kit = new HTMLEditorKit();
        try { new HTMLDocument().setInnerHTML(null, "X"); }
        catch (IllegalStateException ex) { System.out.println(ex.getMessage()); }
        for (int i = 0; i < 6; i++) {
            HTMLDocument doc = (HTMLDocument) kit.createDefaultDocument();
            kit.read(new StringReader("<p>A</p><div id='d'><p>B</p></div><p>C</p>"), doc, 0);
            Element div = doc.getElement("d");
            edit(doc, div, "<p id='n'>new</p>", i);
            System.out.println(i + " " + doc.getText(0,doc.getLength()).replace('\n','|')
                    + " " + range(doc.getElement("d")) + " " + range(doc.getElement("n")));
            if (i == 0 || i == 2 || i == 3) {
                try { edit(doc, doc.getCharacterElement(1), "bad", i); }
                catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
            }
        }
    }
}
