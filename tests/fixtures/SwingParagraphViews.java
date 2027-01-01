import javax.swing.text.*;
import java.awt.Graphics;
import java.awt.Shape;

public class SwingParagraphViews extends ParagraphView {
    private TabSet stops;
    static class Run extends View implements TabableView {
        Run(Element elem) { super(elem); }
        public float getPartialSpan(int start, int end) { return 3f * (end - start); }
        public float getTabbedSpan(float x, TabExpander expander) {
            return getPartialSpan(getStartOffset(), getEndOffset());
        }
        public float getPreferredSpan(int axis) { return getTabbedSpan(0, null); }
        public void paint(Graphics g, Shape a) {}
        public Shape modelToView(int p, Shape a, Position.Bias b) { return a; }
        public int viewToModel(float x, float y, Shape a, Position.Bias[] bias) { return 0; }
    }
    SwingParagraphViews(Element elem) {
        super(elem);
        layoutPool = new BoxView(elem, X_AXIS);
        layoutPool.append(new Run(elem));
    }
    protected TabSet getTabSet() { return stops; }
    void inspect() {
        System.out.println(getAlignment(X_AXIS) + ":" + getAlignment(Y_AXIS));
        System.out.println(getBreakWeight(Y_AXIS, 8f) + ":" +
                (breakView(X_AXIS, 0f, null) == this));
        System.out.println(findOffsetToCharactersInString(new char[] {'\t', '.'}, 1));
        System.out.println(findOffsetToCharactersInString(new char[] {'x'}, 1));
        System.out.println(getPartialSize(1, 6));
        System.out.println(nextTabStop(7, 0));
        for (int align : new int[] { TabStop.ALIGN_LEFT, TabStop.ALIGN_RIGHT,
                TabStop.ALIGN_CENTER, TabStop.ALIGN_DECIMAL, TabStop.ALIGN_BAR }) {
            stops = new TabSet(new TabStop[] { new TabStop(60f, align, TabStop.LEAD_NONE) });
            System.out.println(nextTabStop(3, 0));
        }
        setJustification(StyleConstants.ALIGN_CENTER);
        System.out.println(nextTabStop(3, 0));
    }
    public static void main(String[] args) throws Exception {
        DefaultStyledDocument doc = new DefaultStyledDocument();
        doc.insertString(0, "\t12.34\tabc", null);
        new SwingParagraphViews(doc.getParagraphElement(0)).inspect();
    }
}
