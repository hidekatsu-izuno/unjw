import java.awt.Point;
import java.awt.event.MouseEvent;
import java.io.StringReader;
import java.net.URL;
import javax.swing.JEditorPane;
import javax.swing.event.HyperlinkEvent;
import javax.swing.event.HyperlinkListener;
import javax.swing.text.html.HTMLDocument;
import javax.swing.text.html.HTMLEditorKit;

public class SwingHtmlLinks extends HTMLEditorKit.LinkController implements HyperlinkListener {
    static class Pane extends JEditorPane {
        public int viewToModel(Point p) { return p.x; }
    }
    public void hyperlinkUpdate(HyperlinkEvent e) {
        System.out.println(e.getEventType() + "/" + e.getURL() + "/" + e.getDescription()
                + "/" + e.getSourceElement().getName() + "/" + (e.getInputEvent() == null));
    }
    public static void main(String[] args) throws Exception {
        SwingHtmlLinks controller = new SwingHtmlLinks();
        JEditorPane pane = new Pane();
        HTMLEditorKit kit = new HTMLEditorKit();
        pane.setEditorKit(kit);
        HTMLDocument doc = (HTMLDocument)pane.getDocument();
        kit.read(new StringReader("<a href='next'>click</a>!"), doc, 0);
        doc.setBase(new URL("https://example.invalid/base/"));
        pane.addHyperlinkListener(controller);
        controller.activateLink(2, pane);
        controller.activateLink(6, pane);
        MouseEvent click = new MouseEvent(pane, MouseEvent.MOUSE_CLICKED, 1, 0, 2, 0, 1, false, MouseEvent.BUTTON1);
        controller.mouseClicked(click);
        pane.setEditable(false);
        controller.mouseClicked(click);
        pane.setEnabled(false);
        controller.mouseClicked(click);
    }
}
