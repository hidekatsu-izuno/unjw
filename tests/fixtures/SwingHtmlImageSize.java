import java.io.StringReader;
import javax.swing.text.View;
import javax.swing.text.html.*;

public class SwingHtmlImageSize {
    public static void main(String[] args) throws Exception {
        HTMLEditorKit kit = new HTMLEditorKit();
        HTMLDocument doc = (HTMLDocument)kit.createDefaultDocument();
        kit.read(new StringReader("<html><body><img id='a' hspace='4' vspace='3' border='2' align='middle'><img id='b' alt='missing'></body></html>"),doc,0);
        ImageView image = new ImageView(doc.getElement("a"));
        image.setSize(170, 70);
        System.out.println(image.getPreferredSpan(View.X_AXIS) + "/" + image.getPreferredSpan(View.Y_AXIS));
        System.out.println(image.getAlignment(View.X_AXIS) + "/" + image.getAlignment(View.Y_AXIS));
        ImageView fallback = new ImageView(doc.getElement("b"));
        fallback.setSize(170, 70);
        System.out.println((fallback.getPreferredSpan(View.X_AXIS) > 38) + "/" + (fallback.getPreferredSpan(View.Y_AXIS) > 38));
        System.out.println(fallback.getToolTipText(0,0,null));
    }
}
