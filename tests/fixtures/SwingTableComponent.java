import java.awt.*;
import javax.swing.*;

public class SwingTableComponent extends JTable {
    protected void initializeLocalVars() {
        System.out.println("before/" + getRowCount() + "/" + getRowHeight() + "/" + getEditingRow());
        super.initializeLocalVars();
        System.out.println("after/" + getRowHeight() + "/" + getEditingRow() + "/" + getAutoscrolls());
    }
    SwingTableComponent() { super(2, 3); }
    public static void main(String[] args) {
        JTable t = new SwingTableComponent();
        System.out.println(t.getShowHorizontalLines() + "/" + t.getShowVerticalLines() + "/" + t.getDragEnabled());
        t.addPropertyChangeListener(e -> {
            if (e.getPropertyName().startsWith("show"))
                System.out.println(e.getPropertyName() + "/" + e.getOldValue() + "/" + e.getNewValue());
        });
        t.setShowGrid(false);
        t.setShowVerticalLines(true);
        t.setGridColor(Color.red);
        System.out.println(t.getGridColor() == Color.red);
        try { t.setGridColor(null); } catch (IllegalArgumentException e) { System.out.println("color"); }
        try { t.setDragEnabled(true); } catch (HeadlessException e) { System.out.println("headless"); }
        System.out.println(t.getDropMode() == DropMode.USE_SELECTION);
        t.setDropMode(DropMode.INSERT_ROWS);
        System.out.println(t.getDropMode() == DropMode.INSERT_ROWS && t.getDropLocation() == null);
        try { t.setDropMode(null); } catch (IllegalArgumentException e) { System.out.println("mode"); }
    }
}
