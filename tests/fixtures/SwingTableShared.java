import java.util.Arrays;
import javax.swing.*;
import javax.swing.table.*;
public class SwingTableShared {
    public static void main(String[] args) {
        DefaultTableModel dm = new DefaultTableModel(6,2);
        DefaultListSelectionModel sm = new DefaultListSelectionModel();
        DefaultTableColumnModel cm = new DefaultTableColumnModel();
        cm.addColumn(new TableColumn(1));
        JTable left = new JTable(dm,cm,sm), right = new JTable(dm,null,sm);
        System.out.println(left.getColumnName(0)+"/"+left.getAutoCreateColumnsFromModel()+"/"+right.getColumnCount());
        left.setRowSelectionInterval(2,4);
        dm.insertRow(0,new Object[]{"x","y"});
        System.out.println(Arrays.toString(right.getSelectedRows()));
        dm.removeRow(0);
        System.out.println(Arrays.toString(right.getSelectedRows()));
        right.setSelectionModel(new DefaultListSelectionModel());
        right.setRowSelectionInterval(1,1);
        dm.removeRow(0);
        System.out.println(Arrays.toString(left.getSelectedRows())+"/"+Arrays.toString(right.getSelectedRows()));
        left.setColumnModel(right.getColumnModel());
        System.out.println(left.getColumnCount()+"/"+left.getAutoCreateColumnsFromModel());
        try {left.setColumnModel(null);}catch(IllegalArgumentException e){System.out.println("null columns");}
        try {right.setSelectionModel(null);}catch(IllegalArgumentException e){System.out.println("null selection");}
    }
}
