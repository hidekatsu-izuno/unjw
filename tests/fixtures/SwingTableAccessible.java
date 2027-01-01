import java.awt.Point;
import java.util.Arrays;
import javax.accessibility.*;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTableAccessible {
    public static void main(String[] args) {
        JTable t = new JTable(new Object[][]{{"one", "two"}, {"three", "four"}}, new Object[]{"A","B"});
        t.setSize(150, 60);
        t.setRowHeight(20);
        AccessibleContext context = t.getAccessibleContext();
        AccessibleExtendedTable grid = (AccessibleExtendedTable)context.getAccessibleTable();
        System.out.println((context == t.getAccessibleContext()) + "/" + (context.getAccessibleRole() == AccessibleRole.TABLE));
        System.out.println(grid.getAccessibleRowCount() + "/" + grid.getAccessibleColumnCount() + "/" + context.getAccessibleChildrenCount());
        System.out.println(grid.getAccessibleIndex(1, 0) + "/" + grid.getAccessibleRow(3) + "/" + grid.getAccessibleColumn(2));
        AccessibleContext cell = grid.getAccessibleAt(1, 1).getAccessibleContext();
        System.out.println(cell.getAccessibleName() + "/" + cell.getAccessibleIndexInParent() + "/" + (cell.getAccessibleParent() == t));
        System.out.println(cell.getAccessibleComponent().getBounds().equals(t.getCellRect(1, 1, false)));
        System.out.println(context.getAccessibleComponent().getAccessibleAt(new Point(3, 3)).getAccessibleContext().getAccessibleName());
        System.out.println(context.getAccessibleChild(4) == null && context.getAccessibleChild(-1) == null);
        AccessibleSelection select = context.getAccessibleSelection();
        t.setRowSelectionInterval(1, 1);
        System.out.println(select.getAccessibleSelectionCount() + "/" + select.getAccessibleSelection(0).getAccessibleContext().getAccessibleIndexInParent());
        System.out.println(select.isAccessibleChildSelected(3) + "/" + cell.getAccessibleStateSet().contains(AccessibleState.SELECTED));
        t.setCellSelectionEnabled(true);
        select.clearAccessibleSelection();
        select.addAccessibleSelection(2);
        System.out.println(select.getAccessibleSelectionCount() + "/" + Arrays.toString(grid.getSelectedAccessibleRows()) + "/" + Arrays.toString(grid.getSelectedAccessibleColumns()));
        select.removeAccessibleSelection(2);
        System.out.println(select.getAccessibleSelectionCount());
        select.selectAllAccessibleSelection();
        System.out.println(select.getAccessibleSelectionCount());
        JLabel label = new JLabel("caption");
        grid.setAccessibleCaption(label);
        grid.setAccessibleRowDescription(1,label);
        grid.setAccessibleColumnDescription(0,label);
        System.out.println((grid.getAccessibleCaption() == label) + "/" + (grid.getAccessibleRowDescription(1) == label) + "/" + (grid.getAccessibleColumnDescription(0) == label));
        try { grid.getAccessibleColumnDescription(2); }
        catch (IllegalArgumentException e) { System.out.println("bad index " + e.getMessage()); }
        AccessibleTable header = grid.getAccessibleColumnHeader();
        System.out.println(header.getAccessibleRowCount() + "/" + header.getAccessibleColumnCount() + "/" + header.getAccessibleAt(0,1).getAccessibleContext().getAccessibleName());
        JTableHeader h = t.getTableHeader();
        h.setSize(150, 22);
        AccessibleContext bar = h.getAccessibleContext();
        System.out.println((bar.getAccessibleRole() == AccessibleRole.PANEL) + "/" + bar.getAccessibleChildrenCount());
        AccessibleContext column = bar.getAccessibleChild(0).getAccessibleContext();
        System.out.println(column.getAccessibleName() + "/" + (column.getAccessibleParent() == h) + "/" + column.getAccessibleComponent().getBounds().equals(h.getHeaderRect(0)));
        context.addPropertyChangeListener(event -> {
            if (event.getNewValue() instanceof AccessibleTableModelChange) {
                AccessibleTableModelChange change = (AccessibleTableModelChange)event.getNewValue();
                System.out.println(change.getType() + "/" + change.getFirstRow() + "/" + change.getLastRow() + "/" + change.getFirstColumn() + "/" + change.getLastColumn());
            }
        });
        t.setValueAt("updated",1,1);
        System.out.println(cell.getAccessibleName());
    }
}
