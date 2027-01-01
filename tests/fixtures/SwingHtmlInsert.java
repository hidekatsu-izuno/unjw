import java.io.StringReader;
import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingHtmlInsert {
    static void check(String markup, HTML.Tag tag, int offset, int pop, int push) throws Exception {
        HTMLEditorKit kit = new HTMLEditorKit();
        HTMLDocument d = (HTMLDocument) kit.createDefaultDocument();
        kit.read(new StringReader("<p>abcd</p><p>ef</p>"), d, 0);
        kit.insertHTML(d, offset, markup, pop, push, tag);
        System.out.println(d.getText(0, d.getLength()).replace('\n', '|'));
        for (int p = 0; p <= d.getLength();) {
            Element e = d.getParagraphElement(p);
            System.out.println(e.getName() + "/" + e.getStartOffset() + "/" + e.getEndOffset());
            if (e.getEndOffset() <= p) break;
            p = e.getEndOffset();
        }
    }
    public static void main(String[] args) throws Exception {
        check("<b>xy</b>", HTML.Tag.B, 3, 0, 0);
        check("<p>xy</p>", HTML.Tag.P, 3, 1, 0);
        check("<p>xy</p>", HTML.Tag.P, 6, 1, 0);
        check("<br>", HTML.Tag.BR, 4, 0, 0);
        check("<div>before<b>xy</b>after</div>", HTML.Tag.B, 4, 0, 0);
        check("<b>xy</b>", HTML.Tag.P, 4, 0, 0);
    }
}
