import java.awt.event.MouseEvent;
import java.net.URL;
import javax.swing.JEditorPane;
import javax.swing.event.HyperlinkEvent;
import javax.swing.text.Element;
import javax.swing.text.html.*;

public class SwingHtmlEvent {
    public static void main(String[] args) throws Exception {
        JEditorPane pane = new JEditorPane();
        URL page = new URL("https://example.invalid/frame");
        HTMLDocument document = new HTMLDocument();
        Element source = document.getCharacterElement(0);
        HyperlinkEvent.EventType type = HyperlinkEvent.EventType.ACTIVATED;
        MouseEvent click = new MouseEvent(pane, MouseEvent.MOUSE_CLICKED, 42L, 0, 7, 8, 1, false);
        HTMLFrameHyperlinkEvent[] events = {
            new HTMLFrameHyperlinkEvent(pane, type, page, "other"),
            new HTMLFrameHyperlinkEvent(pane, type, page, "link", "_blank"),
            new HTMLFrameHyperlinkEvent(pane, type, page, source, "_self"),
            new HTMLFrameHyperlinkEvent(pane, type, page, "item", source, "body"),
            new HTMLFrameHyperlinkEvent(pane, type, page, "clicked", source, click, "top")
        };
        for (HTMLFrameHyperlinkEvent e : events) {
            System.out.println(e.getDescription() + "/" + e.getTarget() + "/" +
                    (e.getSourceElement() == source) + "/" + (e.getInputEvent() == click) + "/" +
                    (e.getEventType() == type && e.getSource() == pane && e.getURL() == page));
        }
        System.out.println(FormSubmitEvent.class.getSuperclass() == HTMLFrameHyperlinkEvent.class);
        for (FormSubmitEvent.MethodType m : FormSubmitEvent.MethodType.values()) {
            System.out.println(m + "/" + m.ordinal() + "/" + (m == FormSubmitEvent.MethodType.valueOf(m.name())));
        }
        document.processHTMLFrameHyperlinkEvent(events[0]);
        System.out.println(source.getAttributes().getAttribute(HTML.Attribute.SRC));
        document.processHTMLFrameHyperlinkEvent(events[2]);
        System.out.println(source.getAttributes().getAttribute(HTML.Attribute.SRC));
    }
}
