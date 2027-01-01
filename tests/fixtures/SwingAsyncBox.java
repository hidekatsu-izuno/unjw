import java.util.ArrayList;
import javax.swing.text.*;

public class SwingAsyncBox extends AsyncBoxView {
    static class Queue extends LayoutQueue {
        final ArrayList<Runnable> tasks = new ArrayList<>();
        public void addTask(Runnable r) { tasks.add(r); }
        void drain() {
            System.out.println("tasks=" + tasks.size());
            while (!tasks.isEmpty()) tasks.remove(0).run();
        }
    }
    final Queue queue = new Queue();
    SwingAsyncBox(Element e) { super(e, View.Y_AXIS); }
    protected LayoutQueue getLayoutQueue() { return queue; }
    static class Fixed extends LabelView {
        final int size;
        Fixed(Element e, int n) { super(e); size = n; }
        public float getMinimumSpan(int axis) { return size; }
        public float getPreferredSpan(int axis) { return size + axis + 2; }
        public float getMaximumSpan(int axis) { return size + 20; }
        public float getAlignment(int axis) { return .5f; }
    }
    void dump() {
        System.out.println(getViewCount() + "/" + getPreferredSpan(0) + "/" + getPreferredSpan(1)
            + "/" + getMinimumSpan(0) + "/" + getInsetSpan(1) + "/" + getEstimatedMajorSpan());
    }
    void test() {
        setLeftInset(1);
        setRightInset(2);
        setTopInset(3);
        setBottomInset(4);
        dump();
        setSize(52,50);
        Element e = getElement().getElement(0);
        Fixed a = new Fixed(e,5), b = new Fixed(e,8);
        replace(0,0,new View[]{a,b});
        System.out.println((a.getParent() == this) + "/" + (getView(1) == b) + "/" + (getView(-1) == null));
        queue.drain();
        dump();
        ChildState cs = getChildState(0);
        System.out.println(cs.isLayoutValid() + "/" + cs.getMajorSpan() + "/" + cs.getMinorSpan() + "/" + cs.getMinorOffset());
        setSize(18,60);
        queue.drain();
        System.out.println(cs.getMinorSpan() + "/" + cs.getMinorOffset());
        replace(0,1,null);
        queue.drain();
        System.out.println(a.getParent() == null);
        dump();
    }
    static class Moving extends Fixed {
        Moving(Element e, int n) { super(e,n); }
        public int getNextVisualPositionFrom(int pos, Position.Bias b, java.awt.Shape box,
                                             int direction, Position.Bias[] out) {
            out[0] = Position.Bias.Backward;
            System.out.println(size + "/" + pos + "/" + (b == Position.Bias.Forward) + "/" + (box != null));
            return size == 5 ? -1 : 0;
        }
    }
    void navigation() throws Exception {
        Position.Bias[] out = new Position.Bias[1];
        java.awt.Rectangle box = new java.awt.Rectangle(50, 20);
        System.out.println(getNextVisualPositionFrom(-1, Position.Bias.Forward, box, EAST, out));
        try {
            getNextVisualPositionFrom(1, Position.Bias.Forward, box, WEST, out);
        } catch (BadLocationException e) { System.out.println(e.offsetRequested()); }
        Element e = getElement().getElement(0);
        replace(0, 0, new View[]{new Moving(e,5), new Moving(e,8)});
        queue.drain();
        for (int dir : new int[]{EAST, WEST}) {
            System.out.println(getNextVisualPositionFrom(-1, Position.Bias.Forward, box, dir, out));
        }
    }
    public static void main(String[] args) throws Exception {
        new SwingAsyncBox(new DefaultStyledDocument().getDefaultRootElement()).test();
        new SwingAsyncBox(new DefaultStyledDocument().getDefaultRootElement()).navigation();
    }
}
