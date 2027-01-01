import java.awt.Graphics;
import java.awt.Shape;
import javax.swing.text.*;

@SuppressWarnings("deprecation")
public class SwingTextFlow {
    static class Piece extends View {
        final int start;
        final int end;
        Piece(Element element, int start, int end) {
            super(element);
            this.start = start;
            this.end = end;
        }
        public int getStartOffset() { return start; }
        public int getEndOffset() { return end; }
        public float getPreferredSpan(int axis) { return axis == X_AXIS ? end - start : 1; }
        public int getBreakWeight(int axis, float x, float span) { return GoodBreakWeight; }
        public View breakView(int axis, int pos, float x, float span) {
            return createFragment(pos, Math.min(end, pos + (int)span));
        }
        public View createFragment(int p0, int p1) {
            return new Piece(getElement(), p0, p1);
        }
        public void paint(Graphics g, Shape a) {}
        public Shape modelToView(int pos, Shape a, Position.Bias b) { return a; }
        public int viewToModel(float x, float y, Shape a, Position.Bias[] bias) { return start; }
    }

    static class Pool extends BoxView {
        Pool(Element elem) {
            super(elem, X_AXIS);
            append(new Piece(elem, elem.getStartOffset(), elem.getEndOffset()));
        }
        public int getViewIndex(int pos, Position.Bias bias) { return 0; }
    }

    static class Row extends BoxView {
        Row(Element elem) { super(elem, X_AXIS); }
        public int getStartOffset() { return getView(0).getStartOffset(); }
        public int getEndOffset() { return getView(getViewCount() - 1).getEndOffset(); }
    }

    static class Probe extends FlowView.FlowStrategy {
        void inspect(FlowView flow) {
            View part = createView(flow, 1, 3, 0);
            System.out.println(getLogicalView(flow).getViewCount() + ":" +
                part.getStartOffset() + "-" + part.getEndOffset());
        }
    }

    static class Flow extends FlowView {
        int span;
        Flow(Element elem) {
            super(elem, Y_AXIS);
            System.out.println(strategy.getClass() == FlowStrategy.class);
            layoutPool = new Pool(elem);
            strategy = new Probe();
            ((Probe)strategy).inspect(this);
        }
        protected View createRow() { return new Row(getElement()); }
        public int getFlowSpan(int row) { return span; }
        void show(int width) {
            span = width;
            strategy.layout(this);
            System.out.println(width + ":" + getViewCount() + ":" + getViewIndexAtPosition(3));
            for (int i = 0; i < getViewCount(); i++) {
                View row = getView(i);
                System.out.println(row.getStartOffset() + "-" + row.getEndOffset() +
                    ":" + (row.getView(0).getParent() == row));
            }
        }
    }

    static class UI extends DefaultTextUI {
        protected String getPropertyPrefix() { return "TextArea"; }
        void inspect() {
            System.out.println(getKeymapName());
            System.out.println(getEditorKit(null) instanceof DefaultEditorKit);
            System.out.println(getEditorKit(null) == getEditorKit(null));
            System.out.println(createCaret() instanceof DefaultCaret);
            System.out.println(createHighlighter() instanceof DefaultHighlighter);
        }
    }

    public static void main(String[] args) throws Exception {
        PlainDocument document = new PlainDocument();
        document.insertString(0, "abcde", null);
        Flow flow = new Flow(document.getDefaultRootElement());
        flow.show(2);
        flow.show(4);
        flow.show(8);
        new UI().inspect();
    }
}
