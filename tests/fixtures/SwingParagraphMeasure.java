import java.awt.*;
import java.awt.font.TextAttribute;
import javax.swing.SizeRequirements;
import javax.swing.text.*;

public class SwingParagraphMeasure extends ParagraphView {
    static class Span extends View {
        final int width;
        Span(Element e, int width) { super(e); this.width=width; }
        public int getBreakWeight(int axis, float start, float len) { return BadBreakWeight; }
        public float getPreferredSpan(int axis) { return width; }
        public void paint(Graphics g,Shape bounds){}
        public Shape modelToView(int pos,Shape bounds,Position.Bias bias){return bounds;}
        public int viewToModel(float x,float y,Shape bounds,Position.Bias[] b){return 0;}
    }
    SwingParagraphMeasure(Element element) {
        super(element);
        layoutPool = new BoxView(element, X_AXIS) {
            public float getMinimumSpan(int axis) { return 1; }
            public float getPreferredSpan(int axis) { return 16; }
        };
        layoutPool.append(new Span(element,5));
        layoutPool.append(new Span(element,9));
    }
    void show() {
        for(int indent : new int[]{0,3,-2}) {
            setFirstLineIndent(indent);
            SizeRequirements target = new SizeRequirements();
            SizeRequirements r = calculateMinorAxisRequirements(X_AXIS,target);
            System.out.println((target==r)+"/"+r.minimum+"/"+r.preferred+"/"+r.maximum);
        }
        System.out.println(flipEastAndWestAtEnds(0,Position.Bias.Forward));
        getDocument().putProperty(TextAttribute.RUN_DIRECTION,TextAttribute.RUN_DIRECTION_RTL);
        System.out.println(flipEastAndWestAtEnds(0,Position.Bias.Forward));
    }
    public static void main(String[] args) throws Exception {
        PlainDocument document = new PlainDocument();
        document.insertString(0,"hello world",null);
        new SwingParagraphMeasure(document.getDefaultRootElement().getElement(0)).show();
    }
}
