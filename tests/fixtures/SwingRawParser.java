import java.io.StringReader;
import javax.swing.text.html.*;
import javax.swing.text.html.parser.*;

public class SwingRawParser extends Parser {
    SwingRawParser(DTD d) { super(d); }
    protected void handleError(int line, String message) { System.out.println(line + "/" + message); }
    protected void handleText(char[] data) { System.out.println(new String(data)); }
    protected void handleStartTag(TagElement tag) { System.out.println("+" + tag.getHTMLTag() + "/" + tag.fictional()); }
    protected void handleEndTag(TagElement tag) { System.out.println("-" + tag.getHTMLTag()); }
    public static void main(String[] args) throws Exception {
        new ParserDelegator();
        DTD d = DTD.getDTD("html32");
        SwingRawParser parser = new SwingRawParser(d);
        parser.error("missing", "attr");
        parser.getAttributes().addAttribute("x", "y");
        parser.flushAttributes();
        System.out.println(parser.getAttributes().getAttributeCount() + "/" + parser.makeTag(d.body).getHTMLTag());
        String input = "<html><head></head><body><p>hi</p></body></html>";
        parser.parse(new StringReader(input));
        System.out.println(parser.getCurrentLine() + "/" + parser.getCurrentPos());
        new DocumentParser(d).parse(new StringReader("<p>text<br>more</p>"), new HTMLEditorKit.ParserCallback() {
            public void handleText(char[] data, int pos) { System.out.println(pos + "/" + new String(data)); }
            public void handleStartTag(HTML.Tag t, javax.swing.text.MutableAttributeSet attrs, int pos) {
                System.out.println(t + "/" + pos + "/" + attrs.getAttributeCount());
            }
            public void handleSimpleTag(HTML.Tag t, javax.swing.text.MutableAttributeSet attrs, int pos) {
                System.out.println(t + "/" + pos);
            }
        }, true);
    }
}
