import java.awt.Graphics;
import java.awt.Rectangle;
import java.awt.Shape;
import javax.swing.SizeRequirements;
import javax.swing.text.*;

public class SwingBoxViews extends BoxView {
    static class Child extends View {
        final int preferred;
        Child(Element elem, int preferred) { super(elem); this.preferred = preferred; }
        public float getMinimumSpan(int axis) { return preferred / 2; }
        public float getPreferredSpan(int axis) { return preferred; }
        public float getMaximumSpan(int axis) { return preferred * 2; }
        public float getAlignment(int axis) { return 0.25f; }
        public void paint(Graphics g, Shape a) {}
        public Shape modelToView(int p, Shape a, Position.Bias b) { return a; }
        public int viewToModel(float x, float y, Shape a, Position.Bias[] bias) { return 0; }
    }
    SwingBoxViews(Element elem) {
        super(elem, X_AXIS);
        append(new Child(elem, 10));
        append(new Child(elem, 20));
    }
    void show(int total) {
        int[] spans = new int[2];
        int[] offsets = new int[2];
        layoutMajorAxis(total, X_AXIS, offsets, spans);
        System.out.println(offsets[0] + ":" + spans[0] + "/" + offsets[1] + ":" + spans[1]);
        layoutMinorAxis(total, Y_AXIS, offsets, spans);
        System.out.println(offsets[0] + ":" + spans[0] + "/" + offsets[1] + ":" + spans[1]);
    }
    void verify() {
        SizeRequirements x = calculateMajorAxisRequirements(X_AXIS, null);
        SizeRequirements y = calculateMinorAxisRequirements(Y_AXIS, null);
        System.out.println(x.minimum + "/" + x.preferred + "/" + x.maximum);
        System.out.println(y.minimum + "/" + y.preferred + "/" + y.maximum);
        SizeRequirements baseline = baselineRequirements(Y_AXIS, null);
        System.out.println(baseline.minimum + "/" + baseline.preferred + "/" + baseline.maximum);
        int[] offsets = new int[2];
        int[] spans = new int[2];
        baselineLayout(40, Y_AXIS, offsets, spans);
        System.out.println(offsets[0] + ":" + spans[0] + "/" + offsets[1] + ":" + spans[1]);
        System.out.println(getResizeWeight(X_AXIS) + "/" + getResizeWeight(Y_AXIS));
        for (int size : new int[] {8, 23, 30, 45, 80}) show(size);
        setInsets((short)3, (short)5, (short)2, (short)1);
        setSize(51, 65);
        System.out.println(getWidth() + "/" + getHeight() + "/" + isAllocationValid());
        System.out.println(getOffset(X_AXIS, 1) + "/" + getSpan(Y_AXIS, 1));
        Rectangle rect = getChildAllocation(1, new Rectangle(1, 2, 51, 65)).getBounds();
        System.out.println(rect.x + "/" + rect.y + "/" + rect.width + "/" + rect.height);
        preferenceChanged(getView(0), true, false);
        System.out.println(isLayoutValid(X_AXIS) + "/" + isLayoutValid(Y_AXIS));
    }
    public static void main(String[] args) {
        new SwingBoxViews(new PlainDocument().getDefaultRootElement()).verify();
    }
}
