import java.io.StringReader;
import javax.swing.text.Element;
import javax.swing.text.StyleConstants;
import javax.swing.text.html.HTML;
import javax.swing.text.html.HTMLDocument;
import javax.swing.text.html.HTMLEditorKit;

public class SwingHtmlTree {
    static void tree(HTMLDocument doc, Element e, Element parent) {
        if (e.getDocument() != doc || e.getParentElement() != parent) throw new AssertionError();
        System.out.println(e.getName() + "[" + e.getStartOffset() + "," + e.getEndOffset()
                + "] " + e.getAttributes().getAttribute(StyleConstants.NameAttribute)
                + "/" + e.getAttributes().getAttribute("CR"));
        for (int i = 0; i < e.getElementCount(); i++) tree(doc, e.getElement(i), e);
    }

    public static void main(String[] args) throws Exception {
        HTMLEditorKit kit = new HTMLEditorKit();
        HTMLDocument initial = (HTMLDocument) kit.createDefaultDocument();
        tree(initial, initial.getDefaultRootElement(), null);
        for (String html : new String[] {"hello", "<p>Hello <b>there</b></p><p>two</p>",
                "<html><head><title>T</title></head><body><div id='d'>A<br>B</div></body></html>",
                "<a href='abc'>link</a>!"}) {
            HTMLDocument doc = (HTMLDocument) kit.createDefaultDocument();
            kit.read(new StringReader(html), doc, 0);
            System.out.println(doc.getText(0, doc.getLength()).replace('\n','|'));
            tree(doc, doc.getDefaultRootElement(), null);
            Element div = doc.getElement("d");
            if (div != null) System.out.println(div.getName());
            for (int i = 0; i <= doc.getLength(); i++) {
                Element run = doc.getCharacterElement(i);
                System.out.println(run.getStartOffset() + "/" + doc.getParagraphElement(i).getName()
                        + "/" + run.getAttributes().isDefined(HTML.Tag.B));
            }
        }
    }
}
