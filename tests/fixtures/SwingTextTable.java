import java.awt.Graphics;
import java.awt.Shape;
import javax.swing.SizeRequirements;
import javax.swing.text.*;

@SuppressWarnings("deprecation")
public class SwingTextTable extends TableView {
    static final class Fixed extends View {
        final int width;
        Fixed(Element elem, int width) { super(elem); this.width = width; }
        public float getMinimumSpan(int axis) { return axis == X_AXIS ? width / 2 : 6; }
        public float getPreferredSpan(int axis) { return axis == X_AXIS ? width : 8; }
        public float getMaximumSpan(int axis) { return 200; }
        public void paint(Graphics g, Shape a) {}
        public Shape modelToView(int pos, Shape a, Position.Bias bias) { return a; }
        public int viewToModel(float x, float y, Shape a, Position.Bias[] bias) { return 0; }
    }
    class Row extends TableRow {
        Row(Element e) { super(e); }
        void report() {
            int[] offsets = new int[getViewCount()];
            int[] spans = new int[getViewCount()];
            layoutMajorAxis(100, X_AXIS, offsets, spans);
            System.out.println(offsets[0] + "+" + spans[0] + "/" + offsets[1] + "+" + spans[1]);
        }
    }
    SwingTextTable(Element root) { super(root); }
    void inspect() {
        Element element = getElement().getElement(0);
        TableCell cell = createTableCell(element);
        cell.setGridLocation(2, 4);
        System.out.println(getAxis() + "/" + createTableRow(element).getAxis() + "/" + cell.getAxis());
        System.out.println(cell.getGridRow() + "/" + cell.getGridColumn()
            + "/" + cell.getRowCount() + "/" + cell.getColumnCount());
        Row first = new Row(element);
        first.append(new Fixed(element, 20));
        first.append(new Fixed(element, 30));
        append(first);
        TableRow second = createTableRow(getElement().getElement(1));
        second.append(new Fixed(element, 40));
        second.append(new Fixed(element, 10));
        append(second);
        SizeRequirements out = new SizeRequirements();
        System.out.println(out == calculateMinorAxisRequirements(X_AXIS, out));
        System.out.println(out.minimum + "/" + out.preferred + "/" + out.maximum + "/" + out.alignment);
        System.out.println(first.getMinimumSpan(X_AXIS) + "/" + second.getPreferredSpan(X_AXIS)
            + "/" + first.getResizeWeight(Y_AXIS));
        System.out.println((getViewAtPosition(0,null) == first) + "/" + (getViewAtPosition(getEndOffset(),null) == second));
        layoutMinorAxis(100, X_AXIS, new int[2], new int[2]);
        first.report();
        remove(1);
        System.out.println(calculateMinorAxisRequirements(X_AXIS,null).preferred);
    }
    public static void main(String[] args) throws Exception {
        PlainDocument doc = new PlainDocument();
        doc.insertString(0,"ab\ncd",null);
        new SwingTextTable(doc.getDefaultRootElement()).inspect();
    }
}
