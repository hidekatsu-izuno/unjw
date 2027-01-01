import java.io.StringReader;
import javax.swing.text.*;
import javax.swing.text.html.*;
import javax.swing.text.html.parser.ParserDelegator;

public class SwingHtmlReader {
    static class Reader extends HTMLDocument.HTMLReader {
        StringBuilder log = new StringBuilder();
        Reader(HTMLDocument doc) {
            doc.super(0);
            registerTag(HTML.Tag.B, new Mark());
            registerTag(HTML.Tag.BR, new Mark());
        }
        class Mark extends TagAction {
            public void start(HTML.Tag tag, MutableAttributeSet attr) {
                log.append('+').append(tag).append(attr.getAttribute(HTML.Attribute.ID));
                char[] text = "_@_".toCharArray();
                addContent(text, 1, 1);
            }
            public void end(HTML.Tag tag) {
                log.append('-').append(tag);
            }
        }
        int pending() { return parseBuffer.size(); }
        protected void blockOpen(HTML.Tag tag, MutableAttributeSet a) {
            if (tag == HTML.Tag.P) log.append('[');
            super.blockOpen(tag, a);
        }
        protected void blockClose(HTML.Tag tag) {
            super.blockClose(tag);
            if (tag == HTML.Tag.P) log.append(']');
        }
    }
    public static void main(String[] args) throws Exception {
        HTMLDocument doc = new HTMLDocument();
        Reader r = new Reader(doc);
        String html = "<html><head></head><body><p>x<b id='k'>one</b><br>two</p></body></html>";
        new ParserDelegator().parse(new StringReader(html), r, true);
        System.out.println(r.log + "/" + (r.pending() > 0));
        r.flush();
        System.out.println(doc.getText(0,doc.getLength()).replace('\n','|') + "/" + r.pending());
        r.handleSimpleTag(HTML.Tag.BR, new SimpleAttributeSet(), 0);
        r.handleComment("outside".toCharArray(), 0);
        System.out.println(r.log + "/" + doc.getProperty(HTMLDocument.AdditionalComments));
    }
}
