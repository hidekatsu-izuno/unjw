import java.util.Arrays;
import javax.swing.*;
public class SwingTableSelection {
    static void show(JTable t) {
        ListSelectionModel rows=t.getSelectionModel(), cols=t.getColumnModel().getSelectionModel();
        System.out.println(Arrays.toString(t.getSelectedRows()) + "/" + Arrays.toString(t.getSelectedColumns())
            + "/" + t.getSelectedRowCount() + "/" + t.getSelectedColumnCount()
            + "/" + t.getSelectedRow() + "/" + t.getSelectedColumn());
        System.out.println(rows.getAnchorSelectionIndex()+"/"+rows.getLeadSelectionIndex()
            +"/"+cols.getAnchorSelectionIndex()+"/"+cols.getLeadSelectionIndex()
            +"/"+t.isCellSelected(2,1)+"/"+t.isCellSelected(2,2));
    }
    public static void main(String[] args) {
        JTable t = new JTable(5,4);
        System.out.println(t.getRowSelectionAllowed()+"/"+t.getColumnSelectionAllowed()+"/"+t.getCellSelectionEnabled());
        t.setRowSelectionInterval(1,2);
        t.addRowSelectionInterval(4,4);
        t.setColumnSelectionInterval(0,1);
        show(t);
        t.setCellSelectionEnabled(true);
        t.changeSelection(2,1,false,false);
        show(t);
        t.changeSelection(4,3,false,true);
        show(t);
        t.changeSelection(2,1,true,false);
        t.changeSelection(3,2,true,true);
        show(t);
        t.selectAll();
        show(t);
        t.removeColumnSelectionInterval(1,2);
        t.removeRowSelectionInterval(0,1);
        show(t);
        t.clearSelection();
        show(t);
        t.setSelectionMode(ListSelectionModel.SINGLE_SELECTION);
        t.setRowSelectionInterval(1,3);
        t.addColumnSelectionInterval(0,2);
        show(t);
        try { t.addRowSelectionInterval(2,5); } catch(IllegalArgumentException e) {System.out.println("invalid row");}
        try { t.removeColumnSelectionInterval(-1,0); } catch(IllegalArgumentException e) {System.out.println("invalid column");}
        JTable rows=new JTable(3,0), cols=new JTable(0,3);
        rows.selectAll();
        cols.selectAll();
        System.out.println(rows.getSelectedRowCount()+"/"+cols.getSelectedColumnCount());
        cols.setColumnSelectionAllowed(true);
        cols.selectAll();
        System.out.println(cols.getSelectedColumnCount());
    }
}
