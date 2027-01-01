import java.awt.event.MouseEvent;
import java.io.StringReader;
import javax.swing.JButton;
import javax.swing.text.Element;
import javax.swing.text.html.FormView;
import javax.swing.text.html.HTMLEditorKit;
import javax.swing.text.html.HTMLDocument;

public class SwingFormImageClick extends FormView {
    SwingFormImageClick(Element element) { super(element); }
    protected void imageSubmit(String data) { System.out.println(data); }
    class Handler extends MouseEventListener {}
    void sample() {
        JButton source = new JButton();
        new Handler().mouseReleased(new MouseEvent(source, MouseEvent.MOUSE_RELEASED,
            17L, 0, 12, 35, 1, false));
    }
    public static void main(String[] args) throws Exception {
        HTMLEditorKit kit = new HTMLEditorKit();
        HTMLDocument doc = (HTMLDocument)kit.createDefaultDocument();
        kit.read(new StringReader("<html><body><form>" +
            "<input type='image' id='a' name='go + 1' src='sample.png'>" +
            "<input type='image' id='b' src='sample.png'></form></body></html>"), doc, 0);
        new SwingFormImageClick(doc.getElement("a")).sample();
        new SwingFormImageClick(doc.getElement("b")).sample();
    }
}
