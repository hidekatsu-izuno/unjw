import java.io.StringReader;
import javax.swing.SizeRequirements;
import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingHtmlBoxes {
    static class Sample extends BlockView {
        final StyleSheet sheet;
        Sample(StyleSheet sheet, Element element) {
            super(element, View.Y_AXIS);
            this.sheet = sheet;
            setPropertiesFromAttributes();
        }
        protected StyleSheet getStyleSheet() { return sheet; }
        void inspect() {
            System.out.println(getTopInset() + "/" + getLeftInset() + "/" + getBottomInset() + "/" + getRightInset());
            SizeRequirements req = calculateMinorAxisRequirements(View.X_AXIS, null);
            System.out.println(req.minimum + "/" + req.preferred + "/" + req.maximum + "/" + req.alignment);
            System.out.println(getMinimumSpan(View.X_AXIS) + "/" + getPreferredSpan(View.X_AXIS) + "/" + getMaximumSpan(View.X_AXIS));
        }
        void measure() {
            int[] offsets = new int[2];
            int[] spans = new int[2];
            layoutMinorAxis(160, View.X_AXIS, offsets, spans);
            System.out.println(offsets[0] + "/" + spans[0] + "/" + offsets[1] + "/" + spans[1]);
        }
    }
    static class Leaf extends LabelView {
        final AttributeSet attrs;
        Leaf(Element e, AttributeSet attrs) { super(e); this.attrs = attrs; }
        public AttributeSet getAttributes() { return attrs; }
        public float getMinimumSpan(int axis) { return 12; }
        public float getPreferredSpan(int axis) { return 31; }
        public float getMaximumSpan(int axis) { return 96; }
        public float getAlignment(int axis) { return .25f; }
    }
    public static void main(String[] args) throws Exception {
        HTMLEditorKit kit = new HTMLEditorKit();
        HTMLDocument doc = (HTMLDocument)kit.createDefaultDocument();
        kit.read(new StringReader("<html><body><div id='card'>entry</div></body></html>"), doc, 0);
        StyleSheet sheet = new StyleSheet();
        sheet.addRule("div#card {width: 120pt; padding: 4pt 5pt 6pt 7pt; margin: 2pt; text-align: right}");
        Sample sample = new Sample(sheet, doc.getElement("card"));
        sample.inspect();
        Element text = doc.getCharacterElement(1);
        sample.replace(0, 0, new View[] {
            new Leaf(text, sheet.getDeclaration("width: 50%")),
            new Leaf(text, sheet.getDeclaration("width: 40pt"))
        });
        sample.measure();
    }
}
