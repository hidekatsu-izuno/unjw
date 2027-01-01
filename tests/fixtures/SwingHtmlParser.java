import java.io.StringReader;
import javax.swing.text.ChangedCharSetException;
import javax.swing.text.MutableAttributeSet;
import javax.swing.text.html.HTML;
import javax.swing.text.html.HTMLEditorKit;
import javax.swing.text.html.parser.ParserDelegator;

public class SwingHtmlParser {
    static class Receiver extends HTMLEditorKit.ParserCallback {
        public void handleStartTag(HTML.Tag tag, MutableAttributeSet attrs, int pos) {
            System.out.println("start " + tag + " " + pos + " " + attrs.getAttribute(IMPLIED));
            if (tag == HTML.Tag.A) System.out.println("link " + attrs.getAttribute(HTML.Attribute.HREF));
        }
        public void handleEndTag(HTML.Tag tag, int pos) {
            System.out.println("end " + tag + " " + pos);
        }
        public void handleSimpleTag(HTML.Tag tag, MutableAttributeSet attrs, int pos) {
            System.out.println("simple " + tag + " " + pos + " " + (tag == HTML.Tag.BR));
        }
        public void handleText(char[] text, int pos) {
            System.out.println("text " + new String(text) + " " + pos);
        }
        public void handleComment(char[] text, int pos) {
            System.out.println("comment " + new String(text) + " " + pos);
        }
        public void handleEndOfLineString(String eol) {
            System.out.println("eol " + eol.length() + " " + (int)eol.charAt(0));
        }
        public void flush() { System.out.println("flush"); }
    }

    public static void main(String[] args) throws Exception {
        HTMLEditorKit.Parser p = new ParserDelegator();
        Receiver receiver = new Receiver();
        p.parse(new StringReader("<html><head><title>Page</title></head><body><p>A &amp; B<br>"
                + "<a href='where'>link</a></p><!--note--></body></html>"), receiver, true);
        p.parse(new StringReader("<html><body><p>b</p></body></html>"), receiver, true);
        for (String key : new String[] {"charset","content-type"}) {
            String s = "<html><head><meta http-equiv='" + key + "' content='UTF-8'></head></html>";
            try {
                p.parse(new StringReader(s), new HTMLEditorKit.ParserCallback(), false);
            } catch (ChangedCharSetException change) {
                System.out.println(change.getCharSetSpec() + " " + change.keyEqualsCharSet());
            }
        }
    }
}
