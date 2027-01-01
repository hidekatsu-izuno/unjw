import java.io.StringReader;
import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingCssView {
    static class Sample extends LabelView {
        final StyleSheet sheet;
        Sample(StyleSheet sheet, Element e) { super(e); this.sheet = sheet; }
        public AttributeSet getAttributes() { return sheet.getViewAttributes(this); }
    }
    public static void main(String[] args) throws Exception {
        HTMLEditorKit kit = new HTMLEditorKit();
        HTMLDocument document = (HTMLDocument) kit.createDefaultDocument();
        kit.read(new StringReader("<html><body><p id='intro'>hello <b>world</b></p></body></html>"),document,0);
        StyleSheet rules = new StyleSheet();
        rules.addRule("p#intro {color: red; font-size: 18pt; text-align: center; background-color: blue}");
        rules.addRule("b {font-style: italic}");
        Element paragraph = document.getElement("intro");
        Sample block = new Sample(rules, paragraph);
        Sample run = new Sample(rules, paragraph.getElement(1));
        run.setParent(block);
        AttributeSet a = block.getAttributes();
        System.out.println(a.isDefined(StyleConstants.Alignment) + "/" + StyleConstants.getAlignment(a));
        System.out.println(StyleConstants.getForeground(a).getRGB() + "/" + StyleConstants.getFontSize(a));
        System.out.println(rules.getBackground(a).getRGB());
        AttributeSet b = run.getAttributes();
        System.out.println(b.isDefined(CSS.Attribute.COLOR) + "/" + rules.getForeground(b).getRGB());
        System.out.println(StyleConstants.isBold(b) + "/" + StyleConstants.isItalic(b));
        System.out.println(b.getAttribute(CSS.Attribute.BACKGROUND_COLOR) == null);
    }
}
