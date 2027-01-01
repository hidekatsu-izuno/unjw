import java.io.StringReader;
import java.io.StringWriter;
import javax.swing.text.SimpleAttributeSet;
import javax.swing.text.html.HTML;
import javax.swing.text.html.HTMLDocument;
import javax.swing.text.html.HTMLEditorKit;
import javax.swing.text.html.Option;

public class SwingHtmlRoundTrip {
    public static void main(String[] args) throws Exception {
        SimpleAttributeSet a = new SimpleAttributeSet();
        a.addAttribute(HTML.Attribute.SELECTED, HTML.NULL_ATTRIBUTE_VALUE);
        a.addAttribute(HTML.Attribute.VALUE, "first");
        Option opt = new Option(a);
        opt.setLabel("One");
        a.removeAttribute(HTML.Attribute.VALUE);
        System.out.println(opt + "/" + opt.getValue() + "/" + opt.isSelected());
        Option fallback = new Option(a);
        fallback.setLabel("Two");
        System.out.println(fallback.getValue());

        HTMLEditorKit kit = new HTMLEditorKit();
        for (String markup : new String[] {
            "Hello &amp; goodbye", "<p>Hello <b>there</b></p><p>two</p>",
            "<html><head><title>T</title></head><body><div id='d'>A<br>B</div></body></html>",
            "<a href='abc'>link</a>!"
        }) {
            HTMLDocument doc = (HTMLDocument) kit.createDefaultDocument();
            kit.read(new StringReader(markup), doc, 0);
            StringWriter output = new StringWriter();
            kit.write(output, doc, 0, doc.getLength());
            HTMLDocument reloaded = (HTMLDocument) kit.createDefaultDocument();
            kit.read(new StringReader(output.toString()), reloaded, 0);
            System.out.println(reloaded.getText(0, reloaded.getLength()).replace('\n', '|'));
            System.out.println(output.toString().replace('\n', '|'));
        }
    }
}
