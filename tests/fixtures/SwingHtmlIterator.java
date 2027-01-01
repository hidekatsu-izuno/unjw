import java.io.StringReader;
import javax.swing.text.AttributeSet;
import javax.swing.text.html.HTML;
import javax.swing.text.html.HTMLDocument;
import javax.swing.text.html.HTMLEditorKit;

public class SwingHtmlIterator {
    static void ranges(HTMLDocument doc, HTML.Tag tag) throws Exception {
        HTMLDocument.Iterator it = doc.getIterator(tag);
        System.out.println(tag + "/" + (it.getTag() == tag));
        while (it.isValid()) {
            int start = it.getStartOffset();
            int end = it.getEndOffset();
            AttributeSet attrs = it.getAttributes();
            System.out.println(start + "-" + end + " " + doc.getText(start, end - start)
                    + " " + attrs.getAttribute(HTML.Attribute.HREF));
            it.next();
        }
        System.out.println(it.getStartOffset() + "/" + it.getEndOffset()
                + "/" + (it.getAttributes() == null));
    }

    public static void main(String[] args) throws Exception {
        HTMLEditorKit kit = new HTMLEditorKit();
        HTMLDocument doc = (HTMLDocument) kit.createDefaultDocument();
        System.out.println(doc.getIterator(HTML.Tag.P) == null);
        ranges(doc, HTML.Tag.A);
        String html = "<html><head></head><body><p>X<a href='one'>a<b>bc</b>d</a>"
                + "y<a href='two'>z</a></p></body></html>";
        kit.read(new StringReader(html), doc, 0);
        ranges(doc, HTML.Tag.A);
        ranges(doc, HTML.Tag.B);
        ranges(doc, HTML.Tag.I);
    }
}
