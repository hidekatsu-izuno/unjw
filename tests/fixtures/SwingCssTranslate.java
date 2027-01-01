import java.io.StringReader;
import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingCssTranslate {
    public static void main(String[] args) throws Exception {
        HTMLEditorKit kit = new HTMLEditorKit();
        HTMLDocument document = (HTMLDocument) kit.createDefaultDocument();
        kit.read(new StringReader("<html><body><p id='intro' align='center'>" +
                "<font color='red' face='Dialog'>example</font></p></body></html>"), document, 0);
        Element p = document.getElement("intro");
        StyleSheet sheet = document.getStyleSheet();
        AttributeSet block = sheet.translateHTMLToCSS(p.getAttributes());
        AttributeSet run = sheet.translateHTMLToCSS(p.getElement(0).getAttributes());
        System.out.println(block.getAttribute(CSS.Attribute.TEXT_ALIGN));
        System.out.println(sheet.getForeground(run).getRGB());
        System.out.println(run.getAttribute(CSS.Attribute.FONT_FAMILY));
        try { sheet.translateHTMLToCSS(new SimpleAttributeSet()); }
        catch (ClassCastException ex) { System.out.println("element required"); }
    }
}
